//! Python: parsed with `ruff_python_parser`, resolved against source roots
//! found in the scanned tree and its `pyproject.toml` files.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;

use ruff_python_ast::visitor::{Visitor, walk_stmt};
use ruff_python_ast::{Expr, ExprList, ExprTuple, PySourceType, Stmt, StmtClassDef};
use ruff_python_parser::parse_unchecked_source;

use super::{Import, Language, Project, Resolved, Resolver, SourceFile};

pub struct Python;

impl Language for Python {
    fn name(&self) -> &'static str {
        "python"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["py", "pyi"]
    }

    fn manifests(&self) -> &'static [&'static str] {
        &["pyproject.toml"]
    }

    /// `ABC` and `Protocol` are rare: 77 % of the directories measured in 56
    /// repositories export no contract at all.
    fn has_abstractness(&self) -> bool {
        false
    }

    fn default_excludes(&self) -> &'static [&'static str] {
        &["site-packages", "__pycache__", "venv", "*_pb2.py", "*_pb2_grpc.py", "*_pb2.pyi"]
    }

    fn test_excludes(&self) -> &'static [&'static str] {
        &["test_*.py", "*_test.py", "conftest.py"]
    }

    fn parse(&self, path: &Path, text: &str) -> SourceFile {
        let source_type = if path.extension().is_some_and(|e| e == "pyi") {
            PySourceType::Stub
        } else {
            PySourceType::Python
        };
        // A file with syntax errors still gives the tree of what was readable.
        let parsed = parse_unchecked_source(text, source_type);
        let mut reader = Reader { imports: Vec::new(), in_type_checking: false, in_function: false };
        reader.visit_body(parsed.suite());
        let mut file = SourceFile { imports: reader.imports, ..SourceFile::default() };
        read_exports(parsed.suite(), &mut file);
        let mut bound = BTreeSet::new();
        bound_names(parsed.suite(), &mut bound);
        file.marker = path.file_name().is_some_and(|name| name == "__init__.py") && parsed.suite().is_empty();
        file.declares = bound.into_iter().map(str::to_string).collect();
        file
    }

    fn resolver<'a>(&'a self, project: &'a Project<'a>) -> Box<dyn Resolver + 'a> {
        let index = project.files.iter().enumerate().map(|(i, f)| (f.path.as_str(), i as u32)).collect();
        let roots = source_roots(project);
        let mut tops: HashMap<&str, Vec<usize>> = HashMap::new();
        for file in project.files.iter().filter(|f| f.path.ends_with(".py") || f.path.ends_with(".pyi")) {
            // Every directory above the file that is a root: the path part
            // right below it is a top-level name of that root.
            let path = file.path.as_str();
            let starts = std::iter::once(0).chain(path.match_indices('/').map(|(slash, _)| slash + 1));
            for start in starts {
                let Ok(root) = roots.binary_search_by(|r| r.as_str().cmp(&path[..start.saturating_sub(1)])) else { continue };
                let rest = &path[start..];
                let top = rest.split('/').next().unwrap_or(rest);
                let top = top.strip_suffix(".pyi").or_else(|| top.strip_suffix(".py")).unwrap_or(top);
                let holders = tops.entry(top).or_default();
                if !holders.contains(&root) {
                    holders.push(root);
                }
            }
        }
        for holders in tops.values_mut() {
            holders.sort_unstable();
        }
        Box::new(PythonResolver { files: project.files, index, roots, tops })
    }
}

/// Collects every import statement, wherever it stands in the file.
struct Reader {
    imports: Vec<Import>,
    in_type_checking: bool,
    in_function: bool,
}

impl Reader {
    fn add(&mut self, specifier: String, name: Option<&str>) {
        let type_only = self.in_type_checking;
        // Neither kind runs on load, so one name imported both under
        // `TYPE_CHECKING` and inside a function stays a lazy import.
        let lazy = self.in_function || type_only;
        match self.imports.iter_mut().find(|i| i.specifier == specifier) {
            // A module imported both for types and for values is a value import.
            Some(existing) => {
                existing.type_only &= type_only;
                existing.lazy &= lazy;
            }
            None => self.imports.push(Import {
                specifier,
                type_only,
                unused_as_value: false,
                lazy,
                names: name.map(|n| vec![n.to_string()]).unwrap_or_default(),
                whole: name.is_none(),
            }),
        }
    }
}

impl<'a> Visitor<'a> for Reader {
    fn visit_stmt(&mut self, stmt: &'a Stmt) {
        match stmt {
            Stmt::Import(import) => {
                for alias in &import.names {
                    self.add(alias.name.as_str().to_string(), None);
                }
            }
            Stmt::ImportFrom(import) => {
                let module = format!(
                    "{}{}",
                    ".".repeat(import.level as usize),
                    import.module.as_ref().map_or("", |m| m.as_str())
                );
                for alias in &import.names {
                    if alias.name.as_str() == "*" {
                        self.add(module.clone(), None);
                    } else {
                        self.add(format!("{module}:{}", alias.name.as_str()), Some(alias.name.as_str()));
                    }
                }
            }
            Stmt::FunctionDef(_) => {
                let outer = self.in_function;
                self.in_function = true;
                walk_stmt(self, stmt);
                self.in_function = outer;
            }
            Stmt::If(branch) if is_type_checking(&branch.test) => {
                let outer = self.in_type_checking;
                self.in_type_checking = true;
                self.visit_body(&branch.body);
                self.in_type_checking = outer;
                for clause in &branch.elif_else_clauses {
                    self.visit_elif_else_clause(clause);
                }
            }
            _ => walk_stmt(self, stmt),
        }
    }

    /// An import is a statement and no expression holds one. Not descending
    /// keeps a deeply nested expression from overflowing the stack.
    fn visit_expr(&mut self, _expr: &'a Expr) {}
}

fn is_type_checking(test: &Expr) -> bool {
    match test {
        Expr::Name(name) => name.id.as_str() == "TYPE_CHECKING",
        // `typing.TYPE_CHECKING` under any name: `import typing as t` is common.
        Expr::Attribute(attribute) => {
            attribute.attr.as_str() == "TYPE_CHECKING" && matches!(&*attribute.value, Expr::Name(_))
        }
        _ => false,
    }
}

/// The top-level classes and functions, limited to `__all__` when the file
/// has a plain list of strings there.
fn read_exports(body: &[Stmt], file: &mut SourceFile) {
    let listed = body.iter().find_map(|stmt| {
        let Stmt::Assign(assign) = stmt else { return None };
        let [Expr::Name(target)] = assign.targets.as_slice() else { return None };
        if target.id.as_str() != "__all__" {
            return None;
        }
        let (Expr::List(ExprList { elts, .. }) | Expr::Tuple(ExprTuple { elts, .. })) = &*assign.value
        else {
            return None;
        };
        elts.iter()
            .map(|e| match e {
                Expr::StringLiteral(s) => Some(s.value.to_str().to_string()),
                _ => None,
            })
            .collect::<Option<BTreeSet<_>>>()
    });
    // `__all__ += [...]` makes the first list incomplete: read it as absent.
    let extended = body.iter().any(|stmt| {
        matches!(stmt, Stmt::AugAssign(assign)
            if matches!(&*assign.target, Expr::Name(target) if target.id.as_str() == "__all__"))
    });
    let listed = listed.filter(|_| !extended);
    let mut declared: BTreeMap<&str, bool> = BTreeMap::new();
    for stmt in body {
        match stmt {
            Stmt::FunctionDef(function) => {
                declared.insert(function.name.as_str(), false);
            }
            Stmt::ClassDef(class) => {
                declared.insert(class.name.as_str(), is_abstract(class));
            }
            _ => {}
        }
    }
    // Without `__all__`, a leading underscore marks a name as private.
    declared.retain(|name, _| match &listed {
        Some(names) => names.contains(*name),
        None => !name.starts_with('_'),
    });
    file.exports = declared.len() as u32;
    file.abstract_exports = declared.values().filter(|abstract_| **abstract_).count() as u32;
    file.export_names = declared.keys().map(|name| name.to_string()).collect();
}

/// The names a module binds when it is imported: assignments, functions,
/// classes and imports at the top level, also under `if` and `try` there.
fn bound_names<'a>(body: &'a [Stmt], names: &mut BTreeSet<&'a str>) {
    for stmt in body {
        match stmt {
            Stmt::FunctionDef(function) => {
                names.insert(function.name.as_str());
            }
            Stmt::ClassDef(class) => {
                names.insert(class.name.as_str());
            }
            Stmt::Assign(assign) => {
                names.extend(assign.targets.iter().filter_map(|target| match target {
                    Expr::Name(name) => Some(name.id.as_str()),
                    _ => None,
                }));
            }
            Stmt::AnnAssign(assign) => {
                if let Expr::Name(name) = &*assign.target {
                    names.insert(name.id.as_str());
                }
            }
            Stmt::Import(import) => {
                names.extend(import.names.iter().map(|alias| match &alias.asname {
                    Some(asname) => asname.as_str(),
                    None => alias.name.as_str().split('.').next().unwrap_or_default(),
                }));
            }
            Stmt::ImportFrom(import) => {
                names.extend(
                    import.names.iter().map(|alias| alias.asname.as_ref().unwrap_or(&alias.name).as_str()),
                );
            }
            Stmt::If(branch) => {
                bound_names(&branch.body, names);
                for clause in &branch.elif_else_clauses {
                    bound_names(&clause.body, names);
                }
            }
            Stmt::Try(attempt) => {
                bound_names(&attempt.body, names);
                for handler in &attempt.handlers {
                    let ruff_python_ast::ExceptHandler::ExceptHandler(handler) = handler;
                    bound_names(&handler.body, names);
                }
                bound_names(&attempt.orelse, names);
            }
            _ => {}
        }
    }
}

fn is_abstract(class: &StmtClassDef) -> bool {
    let Some(arguments) = &class.arguments else { return false };
    arguments.args.iter().any(|base| {
        let base = match base {
            Expr::Subscript(subscript) => &*subscript.value,
            other => other,
        };
        matches!(last_name(base), Some("ABC" | "Protocol"))
    }) || arguments.keywords.iter().any(|keyword| {
        keyword.arg.as_ref().is_some_and(|arg| arg.as_str() == "metaclass")
            && last_name(&keyword.value) == Some("ABCMeta")
    })
}

/// `Name` for a plain name, `Name` for `module.Name`.
fn last_name(expr: &Expr) -> Option<&str> {
    match expr {
        Expr::Name(name) => Some(name.id.as_str()),
        Expr::Attribute(attribute) => Some(attribute.attr.as_str()),
        _ => None,
    }
}

/// The directories modules are imported from, relative to the scanned root,
/// sorted and unique: the root, `src`, and what each `pyproject.toml` names.
fn source_roots(project: &Project) -> Vec<String> {
    let mut roots: BTreeSet<String> = BTreeSet::new();
    roots.insert(String::new());
    roots.insert("src".to_string());
    // The manifests of every language are pooled; only `pyproject.toml` counts.
    let pyprojects = project.manifests.iter().filter(|m| m.rsplit('/').next() == Some("pyproject.toml"));
    for manifest in pyprojects {
        let directory = manifest.rsplit_once('/').map_or("", |(directory, _)| directory);
        roots.insert(normalize(directory));
        roots.insert(normalize(&format!("{directory}/src")));
        let Ok(text) = std::fs::read_to_string(project.root.join(manifest)) else { continue };
        let Ok(table) = text.parse::<toml::Table>() else { continue };
        let tool = table.get("tool");
        let find_where = tool
            .and_then(|t| t.get("setuptools")?.get("packages")?.get("find")?.get("where")?.as_array())
            .into_iter()
            .flatten()
            .filter_map(|v| v.as_str());
        let poetry = tool
            .and_then(|t| t.get("poetry")?.get("packages")?.as_array())
            .into_iter()
            .flatten()
            .filter_map(|v| v.get("from")?.as_str());
        for named in find_where.chain(poetry) {
            roots.insert(normalize(&format!("{directory}/{named}")));
        }
    }
    roots.into_iter().collect()
}

/// A relative path without `.`, empty and `..` parts, `/`-separated.
fn normalize(path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    parts.join("/")
}

fn join(directory: &str, name: &str) -> String {
    match (directory.is_empty(), name.is_empty()) {
        (true, _) => name.to_string(),
        (_, true) => directory.to_string(),
        _ => format!("{directory}/{name}"),
    }
}

struct PythonResolver<'a> {
    files: &'a [SourceFile],
    index: HashMap<&'a str, u32>,
    roots: Vec<String>,
    /// Per top-level module or package name, the roots (by number, ascending)
    /// that hold it. An import of a name no root holds is external at once.
    tops: HashMap<&'a str, Vec<usize>>,
}

impl PythonResolver<'_> {
    /// The scanned file of the module at this path without extension: the
    /// module file, else the package's `__init__`, `.py` before `.pyi`.
    fn module_file(&self, path: &str) -> Option<u32> {
        [format!("{path}.py"), format!("{path}/__init__.py"), format!("{path}.pyi"), format!("{path}/__init__.pyi")]
            .iter()
            .find_map(|candidate| self.index.get(candidate.as_str()).copied())
    }

    /// The source roots that hold a module or package with this top-level
    /// name, in the order the importing file sees them: the roots that
    /// contain the file, deepest first, then the others in sorted order.
    fn roots_of(&self, importer: &SourceFile, top: &str) -> Vec<&str> {
        let Some(roots) = self.tops.get(top) else { return Vec::new() };
        let (mut inside, outside): (Vec<&str>, Vec<&str>) = roots.iter().map(|root| self.roots[*root].as_str()).partition(
            |root| root.is_empty() || importer.path.strip_prefix(root).is_some_and(|rest| rest.starts_with('/')),
        );
        inside.sort_by_key(|root| std::cmp::Reverse(root.len()));
        inside.extend(outside);
        inside
    }

    /// Where the import leads, and whether it takes a submodule (`from a
    /// import b` with `a/b.py`) and so the module as a whole.
    fn locate(&self, importer: &SourceFile, import: &Import) -> (Resolved, bool) {
        let (module, name) = match import.specifier.split_once(':') {
            Some((module, name)) => (module, Some(name)),
            None => (import.specifier.as_str(), None),
        };
        let dots = module.bytes().take_while(|b| *b == b'.').count();
        let module = &module[dots..];
        if dots == 0 {
            let path = module.replace('.', "/");
            let top = module.split('.').next().unwrap_or(module);
            // The first root that has the module decides; the name is looked
            // for as a submodule beside that module only.
            for root in self.roots_of(importer, top) {
                let at = join(root, &path);
                if let Some(name) = name
                    && let Some(file) = self.module_file(&join(&at, name))
                {
                    return (Resolved::File(file), true);
                }
                if let Some(file) = self.module_file(&at) {
                    return (Resolved::File(file), false);
                }
            }
            return (Resolved::External, false);
        }
        let mut base: Vec<&str> = importer.path.split('/').collect();
        base.pop();
        if dots - 1 > base.len() {
            return (Resolved::Missing, false);
        }
        base.truncate(base.len() - (dots - 1));
        let at = join(&base.join("/"), &module.replace('.', "/"));
        if let Some(name) = name
            && let Some(file) = self.module_file(&join(&at, name))
        {
            return (Resolved::File(file), true);
        }
        if !module.is_empty() {
            return match self.module_file(&at) {
                Some(file) => (Resolved::File(file), false),
                None => (Resolved::Missing, false),
            };
        }
        // `from . import x` with no scanned module `x`: an edge to the
        // package's `__init__.py` only when that file binds `x`. Otherwise
        // `x` is most often a compiled or excluded submodule, and the edge
        // would close a cycle that is not there.
        let package = [join(&at, "__init__.py"), join(&at, "__init__.pyi")]
            .iter()
            .find_map(|candidate| self.index.get(candidate.as_str()).copied())
            .filter(|file| {
                name.is_some_and(|name| self.files[*file as usize].declares.binary_search_by(|d| d.as_str().cmp(name)).is_ok())
            });
        match package {
            Some(file) => (Resolved::File(file), false),
            None => (Resolved::Missing, false),
        }
    }
}

impl Resolver for PythonResolver<'_> {
    fn resolve(&self, importer: &SourceFile, import: &Import) -> Resolved {
        self.locate(importer, import).0
    }

    fn takes_whole(&self, importer: &SourceFile, import: &Import, _target: u32) -> bool {
        import.whole || self.locate(importer, import).1
    }
}
