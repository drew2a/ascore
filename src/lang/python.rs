//! Python: parsed with `ruff_python_parser`, resolved against source roots
//! found in the scanned tree and its `pyproject.toml` files.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::Path;

use encoding_rs::Encoding;
use ruff_python_ast::visitor::{Visitor, walk_stmt};
use ruff_python_ast::{Expr, ExprList, ExprTuple, PySourceType, Stmt, StmtClassDef};
use ruff_python_parser::parse_unchecked_source;
use ruff_python_stdlib::sys::is_known_standard_library;

use super::interface::{Import, Language, Project, Resolved, Resolver, SourceFile, offsets_to_lines};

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

    /// What setuptools writes: copies of the sources. Directories only, since
    /// `build/lib.py` is a module.
    fn own_excludes(&self) -> &'static [&'static str] {
        &["**/build/lib/", "**/build/lib.*/", "**/build/bdist.*/"]
    }

    fn described_by(&self, path: &str) -> Option<String> {
        path.strip_suffix(".pyi").map(|stem| format!("{stem}.py"))
    }

    /// A file that is not UTF-8 names its encoding in a comment (PEP 263).
    /// Without a known name the foreign characters are replaced: the imports
    /// are ASCII in nearly every file.
    fn decode<'a>(&self, bytes: &'a [u8]) -> Option<Cow<'a, str>> {
        Some(match (std::str::from_utf8(bytes), declared_encoding(bytes)) {
            (Ok(text), _) => Cow::Borrowed(text),
            (Err(_), Some(encoding)) => encoding.decode(bytes).0,
            (Err(_), None) => String::from_utf8_lossy(bytes),
        })
    }

    fn has_lazy_imports(&self) -> bool {
        true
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
        offsets_to_lines(text, &mut reader.imports);
        let mut file = SourceFile { imports: reader.imports, ..SourceFile::default() };
        read_exports(parsed.suite(), &mut file);
        let mut bound = BTreeSet::new();
        bound_names(parsed.suite(), &mut bound);
        file.marker = path.file_name().is_some_and(|name| name == "__init__.py") && parsed.suite().is_empty();
        file.runs_description = attaches_stub(parsed.suite());
        file.declares = bound.into_iter().map(str::to_string).collect();
        file
    }

    fn resolver<'a>(&'a self, project: &'a Project<'a>) -> Box<dyn Resolver + 'a> {
        let index = project.files.iter().enumerate().map(|(i, f)| (f.path.as_str(), i as u32)).collect();
        let (roots, projects): (Vec<String>, Vec<String>) = source_roots(project).into_iter().unzip();
        let mut tops: HashMap<&str, Vec<usize>> = HashMap::new();
        let modules = project.files.iter().map(|f| f.path.as_str()).filter(|p| p.ends_with(".py") || p.ends_with(".pyi"));
        for path in modules.chain(project.links.iter().map(|(link, _)| link.as_str())) {
            // Every directory above the file that is a root: the path part
            // right below it is a top-level name of that root.
            let starts = std::iter::once(0).chain(path.match_indices('/').map(|(slash, _)| slash + 1));
            for start in starts {
                let Ok(root) = roots.binary_search_by(|r| r.as_str().cmp(&path[..start.saturating_sub(1)])) else { continue };
                let holders = tops.entry(top_name(&path[start..])).or_default();
                if !holders.contains(&root) {
                    holders.push(root);
                }
            }
        }
        let links = project.links.iter().map(|(link, directory)| (link.as_str(), directory.as_str())).collect();
        let mut resolver =
            PythonResolver { files: project.files, index, roots, projects, tops, links, self_named: HashMap::new() };
        // A root that is a link, or lies behind one, holds what is in the
        // real directory.
        for (root, path) in resolver.roots.iter().enumerate() {
            let Some(real) = resolver.real_directory(path) else { continue };
            let files = project.files.iter().map(|file| file.path.as_str());
            for path in files.chain(project.links.iter().map(|(link, _)| link.as_str())).filter(|path| holds(&real, path)) {
                let rest = path[real.len()..].trim_start_matches('/');
                let holders = resolver.tops.entry(top_name(rest)).or_default();
                if !holders.contains(&root) {
                    holders.push(root);
                }
            }
        }
        for holders in resolver.tops.values_mut() {
            holders.sort_unstable();
        }
        let mut self_named: HashMap<&str, BTreeSet<&str>> = HashMap::new();
        let imported: HashSet<&str> = project
            .files
            .iter()
            .flat_map(|file| file.imports.iter().filter(|i| !i.type_only))
            .map(|import| split_specifier(&import.specifier).0)
            .filter(|module| !module.starts_with('.'))
            .map(|module| module.split('.').next().unwrap_or(module))
            .collect();
        for file in project.files {
            let packages = resolver.enclosing_packages(&file.path);
            for (at, (root, top)) in packages.iter().enumerate() {
                // The outermost package is always asked. One below it is a
                // package of its own only when what lies above it is no
                // package of the program: the `__init__.py` files above hold no
                // code and no code imports their packages by name (a stray import under
                // `TYPE_CHECKING` does not count). A wrapper
                // in a tree that never imports its outer package cannot be told
                // apart and is read as a root.
                let above = &packages[at + 1..];
                let accidental = above.iter().all(|(root, top)| {
                    !imported.contains(top)
                        && resolver.package(&join(root, top)).is_some_and(|init| resolver.files[init as usize].marker)
                });
                if accidental && resolver.names_itself(file, root, top, above.is_empty()) {
                    self_named.entry(top).or_default().insert(root);
                }
            }
        }
        resolver.self_named = self_named;
        Box::new(resolver)
    }
}

/// `lazy_loader.attach_stub(...)` at the top level of a module, also under
/// `if` and `try` there.
fn attaches_stub(body: &[Stmt]) -> bool {
    let is_call = |value: &Expr| matches!(value, Expr::Call(call) if last_name(&call.func) == Some("attach_stub"));
    body.iter().any(|stmt| match stmt {
        Stmt::Assign(assign) => is_call(&assign.value),
        Stmt::Expr(expression) => is_call(&expression.value),
        Stmt::If(branch) => {
            attaches_stub(&branch.body) || branch.elif_else_clauses.iter().any(|clause| attaches_stub(&clause.body))
        }
        Stmt::Try(attempt) => attaches_stub(&attempt.body) || attaches_stub(&attempt.orelse),
        _ => false,
    })
}

/// Whether the name is a module of the standard library. 3.8 still has the
/// modules that later versions dropped.
fn is_library(name: &str) -> bool {
    [8, 14].iter().any(|minor| is_known_standard_library(*minor, name))
}

/// Collects every import statement, wherever it stands in the file.
struct Reader {
    imports: Vec<Import>,
    in_type_checking: bool,
    in_function: bool,
}

impl Reader {
    fn add(&mut self, specifier: String, name: Option<&str>, offset: u32) {
        let type_only = self.in_type_checking;
        // Neither kind runs on load, so one name imported both under
        // `TYPE_CHECKING` and inside a function stays a lazy import.
        let lazy = self.in_function || type_only;
        match self.imports.iter_mut().find(|i| i.specifier == specifier) {
            // A module imported both for types and for values is a value import.
            Some(existing) => {
                existing.type_only &= type_only;
                existing.lazy &= lazy;
                existing.lines.push(offset);
            }
            None => self.imports.push(Import {
                specifier,
                type_only,
                unused_as_value: false,
                lazy,
                test: false,
                names: name.map(|n| vec![n.to_string()]).unwrap_or_default(),
                whole: name.is_none(),
                lines: vec![offset],
                file: None,
            }),
        }
    }
}

impl<'a> Visitor<'a> for Reader {
    fn visit_stmt(&mut self, stmt: &'a Stmt) {
        match stmt {
            Stmt::Import(import) => {
                for alias in &import.names {
                    self.add(alias.name.as_str().to_string(), None, alias.range.start().to_u32());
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
                        self.add(module.clone(), None, alias.range.start().to_u32());
                    } else {
                        self.add(format!("{module}:{}", alias.name.as_str()), Some(alias.name.as_str()), alias.range.start().to_u32());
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
/// The encoding in the comment `# coding: name` on one of the first two lines.
fn declared_encoding(bytes: &[u8]) -> Option<&'static Encoding> {
    bytes.split(|byte| *byte == b'\n').take(2).find_map(|line| {
        let line = String::from_utf8_lossy(line);
        let (_, rest) = line.trim_start().strip_prefix('#')?.split_once("coding")?;
        let name = rest.strip_prefix([':', '='])?.trim_start();
        let end = name.find(|c: char| !c.is_ascii_alphanumeric() && !"-_.".contains(c)).unwrap_or(name.len());
        let name = name[..end].to_ascii_lowercase().replace('_', "-");
        // Names that Python knows and the web standard of `encoding_rs` does not.
        Encoding::for_label(match name.as_str() {
            "latin-1" | "iso-latin-1" => b"latin1",
            "cp932" | "ms932" => b"shift_jis",
            "cp936" => b"gbk",
            "cp949" => b"euc-kr",
            "mac-roman" => b"macintosh",
            other => other.as_bytes(),
        })
    })
}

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
        // The parser gives a name it cannot read as an empty one.
        None => !name.is_empty() && !name.starts_with('_'),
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
/// Each comes with the directory of the project it belongs to.
fn source_roots(project: &Project) -> BTreeMap<String, String> {
    let mut roots = BTreeMap::from([(String::new(), String::new()), ("src".to_string(), String::new())]);
    let mut add = |root: String, directory: &str| {
        roots.entry(root).or_insert_with(|| directory.to_string());
    };
    // The manifests of every language are pooled; only `pyproject.toml` counts.
    let pyprojects = project.manifests.iter().filter(|m| m.rsplit('/').next() == Some("pyproject.toml"));
    for manifest in pyprojects {
        let directory = manifest.rsplit_once('/').map_or("", |(directory, _)| directory);
        add(normalize(directory), directory);
        add(normalize(&format!("{directory}/src")), directory);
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
            add(normalize(&format!("{directory}/{named}")), directory);
        }
    }
    roots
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

/// The name an import uses for the first part of a path below a root.
fn top_name(path: &str) -> &str {
    let top = path.split('/').next().unwrap_or(path);
    top.strip_suffix(".pyi").or_else(|| top.strip_suffix(".py")).unwrap_or(top)
}

struct PythonResolver<'a> {
    files: &'a [SourceFile],
    index: HashMap<&'a str, u32>,
    roots: Vec<String>,
    /// Per root, the directory of the project it belongs to.
    projects: Vec<String>,
    /// Per top-level module or package name, the roots (by number, ascending)
    /// that hold it. An import of a name no root holds is external at once.
    tops: HashMap<&'a str, Vec<usize>>,
    /// Symbolic links to directories of the tree, by the path of the link.
    links: HashMap<&'a str, &'a str>,
    /// Per name of a top-level package, the directories above it, when some file
    /// of the package imports a submodule of the package by its full name. The directory
    /// above must then be a source root for the package's own files, even
    /// when no `pyproject.toml` says so. Without that proof it is a guess:
    /// `coreml/logging.py` is not what `import logging` means in `coreml`.
    self_named: HashMap<&'a str, BTreeSet<&'a str>>,
}

/// Where an import leads.
struct Located {
    resolved: Resolved,
    /// It takes a submodule (`from a import b` with `a/b.py`) and so the
    /// module as a whole.
    submodule: bool,
    /// The directory the dotted path of the import starts from, when known.
    base: Option<String>,
}

/// Whether the directory, `""` for the root, holds the file at any depth.
fn holds(directory: &str, path: &str) -> bool {
    directory.is_empty() || path.strip_prefix(directory).is_some_and(|rest| rest.starts_with('/'))
}

/// Whether the module has this name at its top level.
fn binds(file: &SourceFile, name: &str) -> bool {
    file.declares.binary_search_by(|declared| declared.as_str().cmp(name)).is_ok()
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
        self.follow(path).and_then(|real| self.file(&real))
    }

    /// The path with its first symbolic link replaced by the real directory,
    /// `None` when no link is on it.
    fn follow(&self, path: &str) -> Option<String> {
        if self.links.is_empty() {
            return None;
        }
        let ends = path.match_indices('/').map(|(slash, _)| slash).chain([path.len()]);
        ends.into_iter().find_map(|end| {
            self.links.get(&path[..end]).map(|to| join(to, path[end..].trim_start_matches('/')))
        })
    }

    /// The real directory behind a path with symbolic links on it.
    fn real_directory(&self, path: &str) -> Option<String> {
        let mut real = self.follow(path)?;
        while let Some(next) = self.follow(&real) {
            real = next;
        }
        Some(real)
    }

    /// The paths a file has: its own, and those through symbolic links. A link
    /// to a directory around itself gives no new place and is left out.
    fn paths_of(&self, path: &str) -> Vec<String> {
        let mut paths = vec![path.to_string()];
        let mut links: Vec<(&str, &str)> =
            self.links.iter().map(|(link, to)| (*link, *to)).filter(|(link, to)| !holds(to, link)).collect();
        links.sort_unstable();
        let mut next = 0;
        while next < paths.len() {
            let path = paths[next].clone();
            // Each link is followed once: two can lead into each other.
            links.retain(|(link, to)| {
                let through = holds(to, &path);
                if through {
                    paths.push(join(link, path[to.len()..].trim_start_matches('/')));
                }
                !through
            });
            next += 1;
        }
        paths
    }

    /// The `__init__` file of the package in this directory.
    fn package(&self, directory: &str) -> Option<u32> {
        self.file(&join(directory, "__init__.py")).or_else(|| self.file(&join(directory, "__init__.pyi")))
    }

    /// For each package around a file, from the innermost out, the directory
    /// above it and its name. Not only the outermost one: an `__init__.py`
    /// above the real package (`python/__init__.py` over `python/paddle`) must
    /// not hide it.
    fn enclosing_packages<'p>(&self, path: &'p str) -> Vec<(&'p str, &'p str)> {
        path.rmatch_indices('/')
            .map(|(slash, _)| &path[..slash])
            .take_while(|directory| self.package(directory).is_some())
            .map(|directory| directory.rsplit_once('/').unwrap_or(("", directory)))
            .collect()
    }

    /// Whether the file imports another submodule of its own top package by the
    /// full name, and the submodule has what the import names. A package called
    /// like a standard library module proves nothing: its `import
    /// logging.handlers` means the library. Only a package made of stubs
    /// describes the library under its own names, and only when it is the
    /// outermost package: one inside another is not told from a wrapper.
    fn names_itself(&self, file: &SourceFile, root: &str, top: &str, outermost: bool) -> bool {
        let directory = join(root, top);
        if is_library(top) && (!outermost || self.files.iter().any(|f| f.path.ends_with(".py") && holds(&directory, &f.path))) {
            return false;
        }
        let another =
            |path: &str| self.module_file(path).map(|f| &self.files[f as usize]).filter(|found| found.path != file.path);
        file.imports.iter().any(|import| {
            let (module, name) = split_specifier(&import.specifier);
            let at = join(root, &module.replace('.', "/"));
            module.split('.').next() == Some(top)
                && (name.is_some_and(|name| another(&join(&at, name)).is_some())
                    || module.contains('.')
                        && another(&at).is_some_and(|found| name.is_none_or(|name| binds(found, name) || binds(found, "*"))))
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
    /// the directories above a package around it that names itself.
    fn roots_of<'s>(&'s self, importer: &'s SourceFile, top: &str) -> Vec<&'s str> {
        let roots = self.tops.get(top).map_or(&[][..], Vec::as_slice);
        let (mut inside, outside): (Vec<&str>, Vec<&str>) =
            roots.iter().map(|root| self.roots[*root].as_str()).partition(|root| holds(root, &importer.path));
        inside.sort_by_key(|root| std::cmp::Reverse(root.len()));
        inside.extend(outside);
        // The test files of a package lie in it too, though its `test`
        // directories are not scanned.
        if let Some(own) = self.self_named.get(top) {
            let paths = self.paths_of(&importer.path);
            inside.extend(own.iter().rev().filter(|root| paths.iter().any(|path| holds(&join(root, top), path))));
        }
        inside
    }

    /// The root in which an import finds a package but not the module below it.
    /// The module may as well belong to a library of the same name, so only
    /// the roots of the importer's own project count.
    fn entered_root(&self, importer: &SourceFile, module: &str) -> Option<String> {
        let top = module.split('.').next().unwrap_or(module);
        if is_library(top) {
            return None;
        }
        let path = module.replace('.', "/");
        let ends = || path.match_indices('/').map(|(slash, _)| slash).chain([path.len()]);
        let entered = self.roots_of(importer, top).into_iter().find(|root| {
            let project = self.roots.iter().position(|known| known == root).map(|at| self.projects[at].as_str());
            project.is_none_or(|project| holds(project, &importer.path))
                && ends().any(|end| self.package(&join(root, &path[..end])).is_some())
        });
        entered.map(str::to_string)
    }

    fn locate(&self, importer: &SourceFile, import: &Import) -> Located {
        let (module, name) = split_specifier(&import.specifier);
        let located = |resolved, submodule, base: &str| Located { resolved, submodule, base: Some(base.to_string()) };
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
            // Python still runs the packages on the way to a module that is
            // compiled, excluded or missing.
            return Located {
                resolved: Resolved::External,
                submodule: false,
                base: self.entered_root(importer, module),
            };
        }
        let mut base: Vec<&str> = importer.path.split('/').collect();
        base.pop();
        if dots - 1 > base.len() {
            return Located { resolved: Resolved::Missing, submodule: false, base: None };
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
            name.is_some_and(|name| binds(&self.files[*file as usize], name))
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

    /// The `__init__.py` files of the packages the import enters. One that holds
    /// the importer is already running, so the import does not start it. Stubs
    /// neither run nor are run.
    fn passes(&self, importer: &SourceFile, import: &Import) -> Vec<u32> {
        if importer.path.ends_with(".pyi") {
            return Vec::new();
        }
        let Located { resolved, base: Some(mut at), .. } = self.locate(importer, import) else { return Vec::new() };
        let paths = self.paths_of(&importer.path);
        import
            .specifier
            .split(['.', ':'])
            .filter(|part| !part.is_empty())
            .filter_map(|part| {
                at = join(&at, part);
                self.package(&at)
            })
            .filter(|&package| {
                let path = self.files[package as usize].path.as_str();
                let directory = path.rsplit_once('/').map_or("", |(directory, _)| directory);
                path.ends_with(".py")
                    && resolved != Resolved::File(package)
                    && !paths.iter().any(|path| holds(directory, path))
            })
            .collect()
    }

    fn enclosing(&self, file: &SourceFile) -> Vec<u32> {
        let paths = self.paths_of(&file.path);
        let above = paths.iter().flat_map(|path| path.rmatch_indices('/').map(|(slash, _)| &path[..slash]));
        above.chain([""]).filter_map(|directory| self.package(directory)).collect()
    }
}
