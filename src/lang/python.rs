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
        let mut reader = Reader { imports: Vec::new(), in_type_checking: false };
        reader.visit_body(parsed.suite());
        let mut file = SourceFile { imports: reader.imports, ..SourceFile::default() };
        read_exports(parsed.suite(), &mut file);
        file
    }

    fn resolver<'a>(&'a self, project: &'a Project<'a>) -> Box<dyn Resolver + 'a> {
        let index = project.files.iter().enumerate().map(|(i, f)| (f.path.as_str(), i as u32)).collect();
        Box::new(PythonResolver { index, roots: source_roots(project) })
    }
}

/// Collects every import statement, wherever it stands in the file.
struct Reader {
    imports: Vec<Import>,
    in_type_checking: bool,
}

impl Reader {
    fn add(&mut self, specifier: String, name: Option<&str>) {
        let type_only = self.in_type_checking;
        match self.imports.iter_mut().find(|i| i.specifier == specifier) {
            // A module imported both for types and for values is a value import.
            Some(existing) => existing.type_only &= type_only,
            None => self.imports.push(Import {
                specifier,
                type_only,
                unused_as_value: false,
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
}

fn is_type_checking(test: &Expr) -> bool {
    match test {
        Expr::Name(name) => name.id.as_str() == "TYPE_CHECKING",
        Expr::Attribute(attribute) => {
            attribute.attr.as_str() == "TYPE_CHECKING"
                && matches!(&*attribute.value, Expr::Name(name) if name.id.as_str() == "typing")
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
    declared.retain(|name, _| listed.as_ref().is_none_or(|names| names.contains(*name)));
    file.exports = declared.len() as u32;
    file.abstract_exports = declared.values().filter(|abstract_| **abstract_).count() as u32;
    file.export_names = declared.keys().map(|name| name.to_string()).collect();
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
    for manifest in project.manifests {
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
    index: HashMap<&'a str, u32>,
    roots: Vec<String>,
}

impl PythonResolver<'_> {
    /// The scanned file of the module at this path without extension: the
    /// module file, else the package's `__init__`, `.py` before `.pyi`.
    fn module_file(&self, path: &str) -> Option<u32> {
        [format!("{path}.py"), format!("{path}/__init__.py"), format!("{path}.pyi"), format!("{path}/__init__.pyi")]
            .iter()
            .find_map(|candidate| self.index.get(candidate.as_str()).copied())
    }

    fn package_file(&self, directory: &str) -> Option<u32> {
        [join(directory, "__init__.py"), join(directory, "__init__.pyi")]
            .iter()
            .find_map(|candidate| self.index.get(candidate.as_str()).copied())
    }

    /// The module `a.b.c` as seen from the importing file: the roots that
    /// contain the file, deepest first, then the others in sorted order.
    fn absolute_module(&self, importer: &SourceFile, dotted: &str) -> Option<u32> {
        let path = dotted.replace('.', "/");
        let (mut inside, outside): (Vec<&String>, Vec<&String>) = self
            .roots
            .iter()
            .partition(|root| root.is_empty() || importer.path.starts_with(&format!("{root}/")));
        inside.sort_by_key(|root| std::cmp::Reverse(root.len()));
        inside.into_iter().chain(outside).find_map(|root| self.module_file(&join(root, &path)))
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
            if let Some(name) = name
                && let Some(file) = self.absolute_module(importer, &format!("{module}.{name}"))
            {
                return (Resolved::File(file), true);
            }
            return match self.absolute_module(importer, module) {
                Some(file) => (Resolved::File(file), false),
                None => (Resolved::External, false),
            };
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
        let file = if module.is_empty() { self.package_file(&at) } else { self.module_file(&at) };
        match file {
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
