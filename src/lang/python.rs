//! Python: parsed with `ruff_python_parser`, resolved against source roots
//! found in the scanned tree and its `pyproject.toml` files.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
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

    fn described_by(&self, path: &str) -> Option<String> {
        path.strip_suffix(".pyi").map(|stem| format!("{stem}.py"))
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
        let modules = project.files.iter().map(|f| f.path.as_str()).filter(|p| p.ends_with(".py") || p.ends_with(".pyi"));
        for path in modules.chain(project.links.iter().map(|(link, _)| link.as_str())) {
            // Every directory above the file that is a root: the path part
            // right below it is a top-level name of that root.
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
        let links = project.links.iter().map(|(link, directory)| (link.as_str(), directory.as_str())).collect();
        let mut resolver =
            PythonResolver { files: project.files, index, roots, tops, links, self_named: HashSet::new() };
        resolver.self_named = project
            .files
            .iter()
            .filter_map(|file| resolver.top_package(&file.path).filter(|top| resolver.names_itself(file, *top)))
            .collect();
        Box::new(resolver)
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
    /// Symbolic links to directories of the tree, by the path of the link.
    links: HashMap<&'a str, &'a str>,
    /// Top-level packages, as (directory above, name), in which some file
    /// imports a submodule of the package by its full name. The directory
    /// above must then be a source root for the package's own files, even
    /// when no `pyproject.toml` says so. Without that proof it is a guess:
    /// `coreml/logging.py` is not what `import logging` means in `coreml`.
    self_named: HashSet<(&'a str, &'a str)>,
}

/// Where an import leads.
struct Located {
    resolved: Resolved,
    /// It takes a submodule (`from a import b` with `a/b.py`) and so the
    /// module as a whole.
    submodule: bool,
    /// The directory the dotted path of the import starts from.
    base: String,
}

/// Whether the directory, `""` for the root, holds the file at any depth.
fn holds(directory: &str, path: &str) -> bool {
    directory.is_empty() || path.strip_prefix(directory).is_some_and(|rest| rest.starts_with('/'))
}

/// `a.b` and `c` of the specifier `a.b:c`.
fn split_specifier(specifier: &str) -> (&str, Option<&str>) {
    match specifier.split_once(':') {
        Some((module, name)) => (module, Some(name)),
        None => (specifier, None),
    }
}

impl PythonResolver<'_> {
    /// The scanned file at this path, also when the path leads through
    /// symbolic links. Each step replaces a link by a real directory.
    fn file(&self, path: &str) -> Option<u32> {
        if let Some(file) = self.index.get(path) {
            return Some(*file);
        }
        if self.links.is_empty() {
            return None;
        }
        path.match_indices('/')
            .find_map(|(slash, _)| self.links.get(&path[..slash]).map(|to| join(to, &path[slash + 1..])))
            .and_then(|real| self.file(&real))
    }

    /// The `__init__` file of the package in this directory.
    fn package(&self, directory: &str) -> Option<u32> {
        self.file(&join(directory, "__init__.py")).or_else(|| self.file(&join(directory, "__init__.pyi")))
    }

    /// The packages around a file, innermost first: each directory with its
    /// `__init__` file.
    fn packages_around<'p>(&self, path: &'p str) -> Vec<(&'p str, u32)> {
        path.rmatch_indices('/')
            .map_while(|(slash, _)| self.package(&path[..slash]).map(|file| (&path[..slash], file)))
            .collect()
    }

    /// The directory above the outermost package around a file, and the name
    /// of that package.
    fn top_package<'p>(&self, path: &'p str) -> Option<(&'p str, &'p str)> {
        let (directory, _) = *self.packages_around(path).last()?;
        Some(directory.rsplit_once('/').unwrap_or(("", directory)))
    }

    /// Whether the file imports a submodule of its own top package by the
    /// full name.
    fn names_itself(&self, file: &SourceFile, (root, top): (&str, &str)) -> bool {
        file.imports.iter().any(|import| {
            let (module, name) = split_specifier(&import.specifier);
            let at = join(root, &module.replace('.', "/"));
            module.split('.').next() == Some(top)
                && (name.is_some_and(|name| self.module_file(&join(&at, name)).is_some())
                    || module.contains('.') && self.module_file(&at).is_some())
        })
    }

    /// The scanned file of the module at this path without extension: the
    /// module file, else the package's `__init__`, `.py` before `.pyi`.
    fn module_file(&self, path: &str) -> Option<u32> {
        [format!("{path}.py"), format!("{path}/__init__.py"), format!("{path}.pyi"), format!("{path}/__init__.pyi")]
            .iter()
            .find_map(|candidate| self.file(candidate))
    }

    /// The source roots that hold a module or package with this top-level
    /// name, in the order the importing file sees them: the roots that
    /// contain the file, deepest first, then the others in sorted order, then
    /// the directory above its own package when that one names itself.
    fn roots_of<'s>(&'s self, importer: &'s SourceFile, top: &str) -> Vec<&'s str> {
        let roots = self.tops.get(top).map_or(&[][..], Vec::as_slice);
        let (mut inside, outside): (Vec<&str>, Vec<&str>) =
            roots.iter().map(|root| self.roots[*root].as_str()).partition(|root| holds(root, &importer.path));
        inside.sort_by_key(|root| std::cmp::Reverse(root.len()));
        inside.extend(outside);
        let own = self.top_package(&importer.path).filter(|own| own.1 == top && self.self_named.contains(own));
        inside.extend(own.map(|(root, _)| root));
        inside
    }

    fn locate(&self, importer: &SourceFile, import: &Import) -> Located {
        let (module, name) = split_specifier(&import.specifier);
        let located = |resolved, submodule, base: &str| Located { resolved, submodule, base: base.to_string() };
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
                    return located(Resolved::File(file), true, root);
                }
                if let Some(file) = self.module_file(&at) {
                    return located(Resolved::File(file), false, root);
                }
            }
            return located(Resolved::External, false, "");
        }
        let mut base: Vec<&str> = importer.path.split('/').collect();
        base.pop();
        if dots - 1 > base.len() {
            return located(Resolved::Missing, false, "");
        }
        base.truncate(base.len() - (dots - 1));
        let base = base.join("/");
        let at = join(&base, &module.replace('.', "/"));
        if let Some(name) = name
            && let Some(file) = self.module_file(&join(&at, name))
        {
            return located(Resolved::File(file), true, &base);
        }
        if !module.is_empty() {
            return match self.module_file(&at) {
                Some(file) => located(Resolved::File(file), false, &base),
                None => located(Resolved::Missing, false, &base),
            };
        }
        // `from . import x` with no scanned module `x`: an edge to the
        // package's `__init__.py` only when that file binds `x`. Otherwise
        // `x` is most often a compiled or excluded submodule, and the edge
        // would close a cycle that is not there.
        let package = self.package(&at).filter(|file| {
                name.is_some_and(|name| self.files[*file as usize].declares.binary_search_by(|d| d.as_str().cmp(name)).is_ok())
            });
        match package {
            Some(file) => located(Resolved::File(file), false, &base),
            None => located(Resolved::Missing, false, &base),
        }
    }
}

impl Resolver for PythonResolver<'_> {
    fn resolve(&self, importer: &SourceFile, import: &Import) -> Resolved {
        self.locate(importer, import).resolved
    }

    fn takes_whole(&self, importer: &SourceFile, import: &Import, _target: u32) -> bool {
        import.whole || self.locate(importer, import).submodule
    }

    /// The `__init__` files of the packages the import enters. One that holds
    /// the importer is already running, so the import does not start it.
    fn passes(&self, importer: &SourceFile, import: &Import) -> Vec<u32> {
        let Located { resolved: Resolved::File(target), base, .. } = self.locate(importer, import) else {
            return Vec::new();
        };
        let mut at = base;
        import
            .specifier
            .split(['.', ':'])
            .filter(|part| !part.is_empty())
            .filter_map(|part| {
                at = join(&at, part);
                self.package(&at)
            })
            .filter(|&package| {
                let directory = self.files[package as usize].path.rsplit_once('/').map_or("", |(directory, _)| directory);
                package != target && !holds(directory, &importer.path)
            })
            .collect()
    }

    fn enclosing(&self, file: &SourceFile) -> Vec<u32> {
        self.packages_around(&file.path).into_iter().map(|(_, package)| package).collect()
    }
}
