//! Go: parsed with `tree-sitter-go`, resolved through the module paths that the
//! `go.mod` files of the tree declare.
//!
//! An import names a package, which is a directory, so the node of the graph is
//! the package and not a file: after parsing, the files of a directory that
//! declare the chosen package name become one `SourceFile` at `<directory>/*.go`
//! (see [`Language::settle`]). The path keeps the `.go` extension so that the
//! file is still known as Go. The files of a directory that are not in its
//! package stay nodes under their own path: they import but nothing imports them.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;

use tree_sitter::{Node, Parser};

use super::interface::{Import, Language, Project, Resolved, Resolver, SourceFile, offsets_to_lines};

pub struct Go;

impl Language for Go {
    fn name(&self) -> &'static str {
        "go"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["go"]
    }

    /// Only `go.mod` is read: every module of the tree is found through its own
    /// `go.mod`, so a `go.work` that lists them would add nothing. A project
    /// that has not moved to modules may keep the same text in `vendor.mod`.
    fn manifests(&self) -> &'static [&'static str] {
        &["go.mod", "vendor.mod"]
    }

    fn default_excludes(&self) -> &'static [&'static str] {
        &["*.pb.go", "*_gen.go", "*.gen.go", "zz_generated*.go", "*_generated.go"]
    }

    /// The directories and files the Go tool itself skips: `testdata` and any name
    /// that starts with `_` (a dot too, which the walk already hides). Another
    /// language may keep real code under such a name (Python's `__init__.py`).
    fn own_excludes(&self) -> &'static [&'static str] {
        &["testdata", "_*"]
    }

    fn test_excludes(&self) -> &'static [&'static str] {
        &["*_test.go"]
    }

    fn follows_links(&self) -> bool {
        false
    }

    fn parse(&self, _path: &Path, text: &str) -> SourceFile {
        thread_local! {
            static PARSER: RefCell<Parser> = RefCell::new({
                let mut parser = Parser::new();
                parser.set_language(&tree_sitter_go::LANGUAGE.into()).expect("the Go grammar matches the parser");
                parser
            });
        }
        let mut file = SourceFile::default();
        // A tree with errors in it still holds the declarations that parsed.
        let Some(tree) = PARSER.with_borrow_mut(|parser| parser.parse(text, None)) else { return file };
        let mut exports = BTreeSet::new();
        let mut abstract_exports = 0;
        let mut cursor = tree.root_node().walk();
        for item in tree.root_node().children(&mut cursor) {
            match item.kind() {
                "package_clause" => {
                    if let Some(name) = item.named_child(0) {
                        file.declares = vec![text[name.byte_range()].to_string()];
                    }
                }
                "import_declaration" => read_imports(item, text, &mut file.imports),
                "function_declaration" => {
                    export(item, text, &mut exports);
                }
                "type_declaration" | "const_declaration" | "var_declaration" => {
                    for spec in specs(item) {
                        // Only a type can be abstract: a variable of an interface type is a value.
                        let is_type = matches!(spec.kind(), "type_spec" | "type_alias");
                        if export(spec, text, &mut exports) && is_type && spec.child_by_field_name("type").is_some_and(|t| t.kind() == "interface_type") {
                            abstract_exports += 1;
                        }
                    }
                }
                _ => {}
            }
        }
        offsets_to_lines(text, &mut file.imports);
        file.exports = exports.len() as u32;
        file.abstract_exports = abstract_exports;
        file.export_names = exports.into_iter().collect();
        file
    }

    /// Replaces the files of each package with one file at `<directory>/*.go`.
    fn settle(&self, files: &mut Vec<SourceFile>, _tests: Option<&[String]>) {
        // A file of this very name would share its path with the node of its directory.
        files.retain(|file| file.path != "*.go" && !file.path.ends_with("/*.go"));
        // A test file may import but is never part of a package that others import.
        let mut directories: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for (number, file) in files.iter().enumerate() {
            if file.path.ends_with(".go") && !file.path.ends_with("_test.go") {
                directories.entry(directory_of(&file.path).to_string()).or_default().push(number);
            }
        }
        let mut merged = Vec::new();
        let mut member = vec![false; files.len()];
        for (directory, numbers) in directories {
            let Some(chosen) = chosen_package(&directory, files, &numbers) else { continue };
            let mut numbers: Vec<usize> = numbers.into_iter().filter(|&number| files[number].declares.first() == Some(&chosen)).collect();
            numbers.sort_by(|&a, &b| files[a].path.cmp(&files[b].path));
            let mut package = SourceFile { declares: vec![chosen], ..SourceFile::default() };
            package.path = if directory.is_empty() { "*.go".to_string() } else { format!("{directory}/*.go") };
            let mut names = BTreeSet::new();
            package.merged_files = numbers.len() as u32 - 1;
            for number in numbers {
                member[number] = true;
                let file = &mut files[number];
                names.extend(std::mem::take(&mut file.export_names));
                package.abstract_exports += file.abstract_exports;
                let written_in = file.path.clone();
                package.imports.extend(std::mem::take(&mut file.imports).into_iter().map(|import| Import { file: Some(written_in.clone()), ..import }));
            }
            // Two files behind different build constraints may declare one name.
            package.exports = names.len() as u32;
            package.abstract_exports = package.abstract_exports.min(package.exports);
            package.export_names = names.into_iter().collect();
            merged.push(package);
        }
        let mut number = 0;
        files.retain(|_| {
            number += 1;
            !member[number - 1]
        });
        files.extend(merged);
    }

    fn resolver<'a>(&'a self, project: &'a Project<'a>) -> Box<dyn Resolver + 'a> {
        Box::new(GoResolver::build(project))
    }
}

fn read_imports(declaration: Node, text: &str, imports: &mut Vec<Import>) {
    let mut cursor = declaration.walk();
    for child in declaration.named_children(&mut cursor) {
        match child.kind() {
            "import_spec" => {
                let Some(path) = child.child_by_field_name("path") else { continue };
                let written = &text[path.byte_range()];
                imports.push(Import {
                    specifier: written.trim_matches(['"', '`']).to_string(),
                    type_only: false,
                    unused_as_value: false,
                    lazy: false,
                    test: false,
                    names: Vec::new(),
                    whole: true,
                    lines: vec![path.start_byte() as u32],
                    file: None,
                });
            }
            "import_spec_list" => read_imports(child, text, imports),
            _ => {}
        }
    }
}

/// The declarations of a `type`, `const` or `var` block, or of a single one.
fn specs(declaration: Node) -> Vec<Node> {
    let mut found = Vec::new();
    let mut cursor = declaration.walk();
    for child in declaration.named_children(&mut cursor) {
        match child.kind() {
            "type_spec" | "type_alias" | "const_spec" | "var_spec" => found.push(child),
            "var_spec_list" => found.extend(specs(child)),
            _ => {}
        }
    }
    found
}

/// Notes the exported names a declaration gives, and whether it gives one.
fn export(declaration: Node, text: &str, exports: &mut BTreeSet<String>) -> bool {
    let mut cursor = declaration.walk();
    let mut any = false;
    for name in declaration.children_by_field_name("name", &mut cursor) {
        let name = &text[name.byte_range()];
        if name.chars().next().is_some_and(char::is_uppercase) {
            exports.insert(name.to_string());
            any = true;
        }
    }
    any
}

/// What a `go.mod` says besides its module path.
struct Module {
    /// The directory of the `go.mod`.
    directory: String,
    /// `replace old => ./dir` for a directory of the tree: the module path, and
    /// the directory.
    replaces: HashMap<String, String>,
}

struct GoResolver<'a> {
    project: &'a Project<'a>,
    /// By the directory of the `go.mod`.
    modules: HashMap<String, Module>,
    /// The directories of the modules that declare each module path, in path order.
    by_path: HashMap<String, Vec<String>>,
    /// The node of the package of each directory.
    packages: HashMap<String, u32>,
}

impl<'a> GoResolver<'a> {
    fn build(project: &'a Project<'a>) -> Self {
        let mut resolver = Self {
            project,
            modules: HashMap::new(),
            by_path: HashMap::new(),
            packages: HashMap::new(),
        };
        for path in project.manifests {
            let directory = directory_of(path).to_string();
            // A `go.mod` beside a `vendor.mod` is the one the Go tool reads.
            let wanted = match path.rsplit('/').next() {
                Some("go.mod") => true,
                Some("vendor.mod") => !project.manifests.contains(&path.replace("vendor.mod", "go.mod")),
                _ => false,
            };
            if !wanted {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(project.root.join(path)) else { continue };
            let (name, replaces) = read_go_mod(&text, &directory);
            if !name.is_empty() {
                resolver.by_path.entry(name).or_default().push(directory.clone());
            }
            resolver.modules.insert(directory.clone(), Module { directory: directory.clone(), replaces });
        }
        for (number, file) in project.files.iter().enumerate() {
            if file.path == "*.go" || file.path.ends_with("/*.go") {
                resolver.packages.insert(directory_of(&file.path).to_string(), number as u32);
            }
        }
        if !resolver.modules.contains_key("")
            && let Some(prefix) = resolver.inferred_root_path()
        {
            // As a `replace` of the root module, the path reaches only the packages
            // that no nested module owns, like the votes that found it.
            resolver.modules.insert(String::new(), Module { directory: String::new(), replaces: HashMap::from([(prefix, String::new())]) });
        }
        resolver
    }

    /// The import path of the root of a tree with no module at its root, as the
    /// imports of its files vote for it. Code from before Go modules sits in a
    /// `GOPATH` and names its own packages by a full path such as
    /// `github.com/acme/app/pkg/x`, while the tree starts at `app`. Each import
    /// whose longest tail is a directory of the tree names the prefix before
    /// that tail. The prefix most imports agree on is the path of the root, if
    /// it has three votes and at least half of all.
    fn inferred_root_path(&self) -> Option<String> {
        let mut votes: HashMap<&str, usize> = HashMap::new();
        let mut cast = 0;
        for file in self.project.files.iter().filter(|file| file.path.ends_with(".go")) {
            if self.module_of(file).is_some() {
                continue;
            }
            for import in &file.imports {
                let specifier = import.specifier.as_str();
                let tails = specifier.match_indices('/').map(|(at, _)| &specifier[at + 1..]).chain([specifier]);
                let local = |tail: &&str| !tail.split('/').any(|part| part == "vendor") && self.packages.contains_key(*tail);
                let Some(tail) = tails.filter(local).max_by_key(|tail| tail.len()) else { continue };
                if let Some(prefix) = specifier[..specifier.len() - tail.len()].strip_suffix('/') {
                    *votes.entry(prefix).or_default() += 1;
                    cast += 1;
                }
            }
        }
        let (prefix, count) = votes.into_iter().max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(a.0)))?;
        (count >= 3 && count * 2 >= cast).then(|| prefix.to_string())
    }

    /// The `go.mod` nearest above the file.
    fn module_of(&self, file: &SourceFile) -> Option<&Module> {
        let mut directory = directory_of(&file.path);
        loop {
            if let Some(module) = self.modules.get(directory) {
                return Some(module);
            }
            if directory.is_empty() {
                return None;
            }
            directory = directory_of(directory);
        }
    }

    /// The directory of the module with this path. When several `go.mod` files
    /// declare it, the importer's own module wins, then the shallowest directory.
    fn directory_of_module(&self, importer: &Module, path: &str) -> Option<&String> {
        let candidates = self.by_path.get(path)?;
        let depth = |directory: &&String| directory.matches('/').count() + usize::from(!directory.is_empty());
        candidates.iter().find(|directory| **directory == importer.directory).or_else(|| candidates.iter().min_by_key(depth))
    }

    /// The directory of the tree an import path names: the longest `replace`
    /// of the importer's module or module path of the tree that starts it.
    fn directory_of_import(&self, module: &Module, path: &str) -> Option<String> {
        let mut prefix = path;
        loop {
            let rest = path[prefix.len()..].trim_start_matches('/');
            let base = module.replaces.get(prefix).or_else(|| self.directory_of_module(module, prefix));
            if let Some(base) = base {
                return Some(match (base.as_str(), rest) {
                    (base, "") => base.to_string(),
                    ("", rest) => rest.to_string(),
                    (base, rest) => format!("{base}/{rest}"),
                });
            }
            prefix = prefix.rsplit_once('/')?.0;
        }
    }
}

impl Resolver for GoResolver<'_> {
    fn resolve(&self, importer: &SourceFile, import: &Import) -> Resolved {
        if import.specifier == "C" {
            return Resolved::External;
        }
        let Some(module) = self.module_of(importer) else { return Resolved::External };
        let Some(directory) = self.directory_of_import(module, &import.specifier) else { return Resolved::External };
        match self.packages.get(&directory) {
            Some(&package) => Resolved::File(package),
            None if self.project.root.join(&directory).is_dir() => Resolved::Missing,
            None => Resolved::External,
        }
    }
}

/// The name of the package of a directory, given the numbers of its files, or
/// `None` when no file names one.
fn chosen_package(directory: &str, files: &[SourceFile], numbers: &[usize]) -> Option<String> {
    let packages: Vec<&str> = numbers.iter().map(|&number| files[number].declares.first().map_or("", String::as_str)).collect();
    // A directory may hold an external test package beside the real one.
    // A file with no package clause belongs to no package, and must not win a tie.
    let own = |package: &&str| !package.is_empty() && !package.ends_with("_test");
    // A `main` package cannot be imported: it is the package of a directory only when
    // no file there declares another name (a generator kept out of the build by a constraint).
    let only_main = packages.iter().copied().filter(own).all(|package| package == "main");
    let own = |package: &&str| own(package) && (only_main || *package != "main");
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for package in packages.iter().copied().filter(own) {
        *counts.entry(package).or_default() += 1;
    }
    // On a tie the name of the directory wins: a `package main` file kept out of the
    // build by a constraint (`//go:build ignore`) must not take the package from the real one.
    let named = directory.rsplit('/').next().unwrap_or("");
    counts
        .into_iter()
        .max_by(|a, b| a.1.cmp(&b.1).then((a.0 == named).cmp(&(b.0 == named))).then(b.0.cmp(a.0)))
        .map(|(package, _)| package.to_string())
}

fn directory_of(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(directory, _)| directory)
}

/// The module path and the `replace` directives that point into the tree, from
/// the text of a `go.mod` in `directory`. The file is read by hand: the
/// grammar crate for it needs an older `tree-sitter` than the Go grammar does.
fn read_go_mod(text: &str, directory: &str) -> (String, HashMap<String, String>) {
    let mut name = String::new();
    let mut replaces = HashMap::new();
    let mut in_block = false;
    for line in text.lines() {
        let line = line.split("//").next().unwrap_or("");
        let words: Vec<&str> = line.split_whitespace().map(|word| word.trim_matches(['"', '`'])).collect();
        let directive = match (in_block, words.as_slice()) {
            (_, []) => continue,
            (true, [")"]) => {
                in_block = false;
                continue;
            }
            (true, words) => words,
            (false, ["replace", "(", ..]) | (false, ["replace("]) => {
                in_block = true;
                continue;
            }
            (false, ["replace", rest @ ..]) => rest,
            (false, ["module", path, ..]) => {
                name = path.to_string();
                continue;
            }
            _ => continue,
        };
        let Some(arrow) = directive.iter().position(|word| *word == "=>") else { continue };
        let (Some(old), Some(new)) = (directive.first(), directive.get(arrow + 1)) else { continue };
        let local = matches!(*new, "." | "..") || new.starts_with("./") || new.starts_with("../");
        if local && let Some(target) = join(directory, new) {
            replaces.insert(old.to_string(), target);
        }
    }
    (name, replaces)
}

/// `relative` below `directory`, without `.` and `..`; `None` when it leaves
/// the tree.
fn join(directory: &str, relative: &str) -> Option<String> {
    let mut parts: Vec<&str> = directory.split('/').filter(|part| !part.is_empty()).collect();
    for part in relative.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            part => parts.push(part),
        }
    }
    Some(parts.join("/"))
}
