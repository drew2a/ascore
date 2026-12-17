//! The seam between a programming language and the language-independent
//! rest: a language says which files are its sources, reads the imports and
//! exports of one, and resolves an import to a file. The graph, the metrics
//! and the report never look at source text.
//!
//! To add a language: implement [`Language`] in a new module and list it in
//! [`languages`].

pub mod ecmascript;
pub mod python;
pub mod rust;

use std::borrow::Cow;
use std::collections::HashMap;
use std::path::Path;

use crate::graph::EdgeKind;

/// One import of a file, as written in the source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Import {
    pub specifier: String,
    /// Needed only by the compiler or type checker and gone at run time
    /// (TypeScript's `import type`), so it cannot form a runtime cycle.
    pub type_only: bool,
    /// The compiler erases this import because no name it brings in is used
    /// as a value (inferred from the file alone). It counts as type-only
    /// unless the project's compiler settings keep unused imports, which
    /// only the resolver can see: see [`Resolver::edge_kind`].
    pub unused_as_value: bool,
    /// Does not run when the file is loaded, only when a function is called.
    pub lazy: bool,
    /// Stands in test code of a file that is not a test: it uses what it names
    /// and is no import of the file.
    pub test: bool,
    /// The exports of the target this import names, sorted, `default` for
    /// the default export. Meaningless when `whole` is set.
    pub names: Vec<String>,
    /// The import uses every export of its target: a namespace import, an
    /// import without names, `export * from`, `import()` or `require()`.
    pub whole: bool,
    /// The lines of the file that hold this import, from 1, ascending. Empty
    /// when it is written in another file (a stub that describes the module).
    pub lines: Vec<u32>,
}

/// Turns the byte offsets that a parser has put into `lines` into line
/// numbers. It reads the text once, however many imports there are: a bundle
/// can hold thousands in megabytes.
pub fn offsets_to_lines(text: &str, imports: &mut [Import]) {
    let mut offsets: Vec<&mut u32> = imports.iter_mut().flat_map(|import| &mut import.lines).collect();
    offsets.sort_unstable();
    let (mut line, mut read) = (1, 0);
    for offset in offsets {
        let end = (*offset as usize).min(text.len());
        line += text.as_bytes()[read..end].iter().filter(|&&byte| byte == b'\n').count() as u32;
        read = end;
        *offset = line;
    }
    for import in imports {
        import.lines.sort_unstable();
        import.lines.dedup();
    }
}

/// What a language reads from one source file.
#[derive(Debug, Clone, Default)]
pub struct SourceFile {
    /// Path relative to the scanned root, with `/` separators.
    pub path: String,
    pub imports: Vec<Import>,
    /// Exported declarations, and how many of them are pure contracts
    /// (interfaces, type aliases, abstract classes) — Martin's abstractness.
    pub exports: u32,
    pub abstract_exports: u32,
    /// The names the file exports, sorted and unique, `default` for the
    /// default export. `export * from` adds none.
    pub export_names: Vec<String>,
    /// What the file provides besides its exports, for the resolver of its
    /// own language to look up: in Python, every name bound at the top
    /// level. Sorted and unique.
    pub declares: Vec<String>,
    /// The module reads the file that describes it when it runs, and loads the
    /// imports written there on first use (Python's `lazy_loader.attach_stub`).
    pub runs_description: bool,
    /// The file holds no code of its own: it marks its directory as a package
    /// (Python's empty `__init__.py`) or describes a module beside it (see
    /// [`Language::described_by`]). It is not a file of the graph.
    pub marker: bool,
}

/// Everything a resolver may look at: the scanned tree as a whole.
pub struct Project<'a> {
    /// Absolute, canonical path of the scanned directory.
    pub root: &'a Path,
    /// Every scanned source file of every language, sorted by path, with the
    /// markers (see [`SourceFile::marker`]) after all others.
    pub files: &'a [SourceFile],
    /// The manifest files found (see [`Language::manifests`]), sorted, as
    /// paths relative to the root.
    pub manifests: &'a [String],
    /// Symbolic links to directories of the tree: (link, directory), sorted.
    pub links: &'a [(String, String)],
    index: HashMap<&'a str, u32>,
}

impl<'a> Project<'a> {
    pub fn new(
        root: &'a Path,
        files: &'a [SourceFile],
        manifests: &'a [String],
        links: &'a [(String, String)],
    ) -> Self {
        let index = files.iter().enumerate().map(|(i, f)| (f.path.as_str(), i as u32)).collect();
        Self { root, files, manifests, links, index }
    }

    /// The number of the scanned file at this absolute path, if it is one.
    /// The match is exact and case-sensitive on every platform.
    pub fn file_at(&self, absolute: &Path) -> Option<u32> {
        let relative = absolute.strip_prefix(self.root).ok()?.to_str()?;
        if std::path::MAIN_SEPARATOR == '/' {
            self.index.get(relative).copied()
        } else {
            self.index.get(relative.replace('\\', "/").as_str()).copied()
        }
    }
}

/// Where an import leads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resolved {
    /// A scanned file: an edge of the graph.
    File(u32),
    /// A library, a built-in, or a file outside the scanned set.
    External,
    /// An import of something local that is not a scanned source file
    /// (an asset, a style sheet, data, an excluded or missing file).
    Missing,
}

/// Resolves the imports of one language within one project. Called from
/// many threads at once.
pub trait Resolver: Sync {
    fn resolve(&self, importer: &SourceFile, import: &Import) -> Resolved;

    /// The files this import runs on the way to its target without naming them
    /// (see [`crate::graph::Graph::package_edges`]).
    fn passes(&self, _importer: &SourceFile, _import: &Import) -> Vec<u32> {
        Vec::new()
    }

    /// The files that run before this one whoever imports it, or that the
    /// compiler reads because of this one (Rust's `mod x;`)
    /// (see [`crate::graph::Graph::enclosing`]).
    fn enclosing(&self, _file: &SourceFile) -> Vec<u32> {
        Vec::new()
    }

    /// Whether the import runs when the file is loaded, runs later, is erased
    /// though not marked as type-only, or is marked.
    fn edge_kind(&self, _importer: &SourceFile, import: &Import) -> EdgeKind {
        if import.type_only {
            EdgeKind::Marked
        } else if import.lazy {
            EdgeKind::Lazy
        } else {
            EdgeKind::Value
        }
    }

    /// Whether the import takes every export of its target. By default this
    /// is what the import says; a language may know better once it has
    /// resolved it (Python's `from a import b`, where `b` is a module).
    fn takes_whole(&self, _importer: &SourceFile, import: &Import, _target: u32) -> bool {
        import.whole
    }
}

pub trait Language: Sync {
    fn name(&self) -> &'static str;

    /// File extensions (without the dot) of this language's sources.
    fn extensions(&self) -> &'static [&'static str];

    /// Names of files the resolver needs besides the sources, such as
    /// `package.json`. The walk collects them into [`Project::manifests`].
    fn manifests(&self) -> &'static [&'static str] {
        &[]
    }

    /// Whether exported declarations tell contracts from implementations
    /// often enough for Martin's abstractness to mean something.
    fn has_abstractness(&self) -> bool {
        true
    }

    /// Whether an import inside a function counts as lazy (see [`Import::lazy`]).
    fn has_lazy_imports(&self) -> bool {
        false
    }

    /// The text of a source file. A file without one exists but imports nothing.
    fn decode<'a>(&self, bytes: &'a [u8]) -> Option<Cow<'a, str>> {
        std::str::from_utf8(bytes).ok().map(Cow::Borrowed)
    }

    /// Paths that are never this language's architecture — installed
    /// dependencies, minified bundles — in `.gitignore` syntax. The lists of
    /// all languages are pooled and applied to every file, so a pattern may
    /// only name this language's file extension or a directory that no other
    /// language uses.
    fn default_excludes(&self) -> &'static [&'static str];

    /// This language's conventions for test code, in `.gitignore` syntax.
    /// Pooled like `default_excludes`, under the same rule.
    fn test_excludes(&self) -> &'static [&'static str];

    /// Like `default_excludes`, for names that another language may give to a
    /// package of real code (`build`). Applied to this language's files only.
    fn own_excludes(&self) -> &'static [&'static str] {
        &[]
    }

    /// Like `test_excludes`, applied to this language's files only.
    fn own_test_excludes(&self) -> &'static [&'static str] {
        &[]
    }

    /// The module a file of this path would only describe (Python's stub
    /// `b.pyi` for `b.py`). When that module is in the tree, the describing
    /// file is not a file of the graph.
    fn described_by(&self, _path: &str) -> Option<String> {
        None
    }

    /// Whether an import may lead through a symbolic link to a directory
    /// (see [`Project::links`]).
    fn follows_links(&self) -> bool {
        true
    }

    /// Reads the imports and exports of one file. Called from many threads
    /// at once; `path` is only for telling dialects apart (`.ts` / `.tsx`).
    /// The caller fills in [`SourceFile::path`].
    fn parse(&self, path: &Path, text: &str) -> SourceFile;

    /// Corrects [`SourceFile::marker`] once every file is read, for a language
    /// where other files decide it. `tests` are the test files that the
    /// scan leaves out, or `None` when they are scanned like any others.
    fn settle(&self, _files: &mut [SourceFile], _tests: Option<&[String]>) {}

    /// Prepares import resolution for a project. Whatever index the language
    /// needs (packages by name, modules by path) is built here, once.
    fn resolver<'a>(&'a self, project: &'a Project<'a>) -> Box<dyn Resolver + 'a>;
}

/// Every supported language. The order is fixed: it decides nothing but
/// must not change between runs.
pub fn languages() -> &'static [&'static dyn Language] {
    &[&ecmascript::Ecmascript, &python::Python, &rust::Rust]
}

/// The language that owns a file, by its extension.
pub fn language_of(path: &Path) -> Option<&'static dyn Language> {
    let extension = path.extension()?.to_str()?;
    languages().iter().copied().find(|language| language.extensions().contains(&extension))
}
