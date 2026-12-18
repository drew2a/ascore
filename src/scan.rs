//! Finds the source files of a tree and has each one's language read it.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use ignore::overrides::OverrideBuilder;
use ignore::{WalkBuilder, WalkState};
use rayon::prelude::*;

use crate::config::Options;
use crate::lang::{Import, Language, SourceFile, language_of, languages};
use crate::patterns::Patterns;

/// The files of a tree, sorted by path: the sources of every supported
/// language, and the manifest files their resolvers asked for.
pub struct Tree {
    pub root: PathBuf,
    pub sources: Vec<String>,
    pub manifests: Vec<String>,
    /// Symbolic links to directories of the tree, as (link, directory). The
    /// walk does not follow them; an import may lead through one.
    pub links: Vec<(String, String)>,
    /// Sources that only the built-in test exclusions keep out of `sources`.
    /// They are not part of the scanned code; they are read for the names
    /// they import from it.
    pub tests: Vec<String>,
    /// Test files are scanned like any others.
    pub with_tests: bool,
}

/// Walks `root`, honouring `.gitignore` files inside it and the exclusions.
///
/// Only ignore files inside the tree count: the user's global gitignore and
/// `.git/info/exclude` differ between machines and would make the result
/// depend on where it runs.
pub fn walk_tree(root: &Path, options: &Options) -> Result<Tree, String> {
    let root = std::fs::canonicalize(root)
        .map_err(|e| format!("cannot open {}: {e}", root.display()))?;
    if !root.is_dir() {
        return Err(format!("{} is not a directory", root.display()));
    }

    // The walk keeps the test files so that they can be told apart from the
    // sources afterwards; everything else excluded never enters it.
    let mut overrides = OverrideBuilder::new(&root);
    for pattern in options.walk_exclude_patterns() {
        // An override that starts with `!` excludes; a plain one would turn
        // the whole set into an allow-list.
        overrides
            .add(&format!("!{pattern}"))
            .map_err(|e| format!("bad exclude pattern {pattern:?}: {e}"))?;
    }
    let overrides = overrides.build().map_err(|e| e.to_string())?;

    let links: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());
    let found: Mutex<(Vec<String>, Vec<String>)> = Mutex::new((Vec::new(), Vec::new()));
    WalkBuilder::new(&root)
        .hidden(true)
        .parents(false)
        .git_global(false)
        .git_exclude(false)
        .git_ignore(true)
        .require_git(false)
        .follow_links(false)
        .overrides(overrides)
        .build_parallel()
        .run(|| {
            let mut batch = Batch { found: &found, sources: Vec::new(), manifests: Vec::new() };
            let (root, links) = (&root, &links);
            Box::new(move |entry: Result<ignore::DirEntry, ignore::Error>| {
                if let Ok(entry) = &entry
                    && entry.file_type().is_some_and(|t| t.is_symlink())
                    && let Ok(target) = std::fs::canonicalize(entry.path())
                    && target.is_dir()
                    && let (Some(link), Some(directory)) = (relative(root, entry.path()), relative(root, &target))
                {
                    links.lock().unwrap().push((link, directory));
                }
                if let Ok(entry) = entry
                    && entry.file_type().is_some_and(|t| t.is_file())
                    && let Some(rel) = relative(root, entry.path())
                {
                    if manifest_language(&rel).is_some() {
                        batch.manifests.push(rel);
                    } else if language_of(entry.path()).is_some() {
                        batch.sources.push(rel);
                    }
                }
                if batch.sources.len() >= 256 {
                    batch.flush();
                }
                WalkState::Continue
            }) as Box<dyn FnMut(_) -> WalkState + Send>
        });
    let (mut sources, mut manifests) = found.into_inner().unwrap();
    let mut links = links.into_inner().unwrap();
    // A test directory's own manifests and links must not influence resolution either.
    let tests = Patterns::new(&options.test_exclude_patterns(), "test exclude")?;
    manifests.retain(|path| !tests.matches(path));
    let (mut link_excludes, mut own_tests) = (Vec::new(), Vec::new());
    for language in languages() {
        let excluded = Patterns::new(options.own_exclude_patterns(*language), "exclude")?;
        let test = Patterns::new(options.own_test_exclude_patterns(*language), "test exclude")?;
        sources.retain(|path| !is(language_of(path.as_ref()), *language) || !excluded.matches(path));
        manifests.retain(|path| {
            !is(manifest_language(path), *language) || !(excluded.matches(path) || test.matches(path))
        });
        if language.follows_links() {
            link_excludes.push(excluded);
        }
        own_tests.push(test);
    }
    // A link belongs to no language, so it goes when every language that follows links excludes it.
    links.retain(|(link, _)| !link_excludes.iter().all(|excluded| excluded.matches(&format!("{link}/file"))));
    let is_test = |path: &String| {
        let own = languages().iter().position(|language| is(language_of(path.as_ref()), *language));
        tests.matches(path) || own.is_some_and(|i| own_tests[i].matches(path))
    };
    // As a file below the link, so that a link called `tests` matches too.
    links.retain(|(link, _)| !tests.matches(&format!("{link}/file")));
    let (mut tests_found, mut sources): (Vec<String>, Vec<String>) =
        sources.into_iter().partition(is_test);
    sources.sort_unstable();
    tests_found.sort_unstable();
    manifests.sort_unstable();
    links.sort_unstable();
    Ok(Tree { root, sources, manifests, links, tests: tests_found, with_tests: options.test_exclude_patterns().is_empty() })
}

/// What one walker thread has found and not yet handed over. Threads collect
/// locally to keep the lock out of the hot path; dropping the batch (when the
/// walk ends) hands over the rest.
struct Batch<'a> {
    found: &'a Mutex<(Vec<String>, Vec<String>)>,
    sources: Vec<String>,
    manifests: Vec<String>,
}

impl Batch<'_> {
    fn flush(&mut self) {
        let mut found = self.found.lock().unwrap();
        found.0.append(&mut self.sources);
        found.1.append(&mut self.manifests);
    }
}

impl Drop for Batch<'_> {
    fn drop(&mut self) {
        self.flush();
    }
}

fn relative(root: &Path, path: &Path) -> Option<String> {
    let rel = path.strip_prefix(root).ok()?.to_str()?;
    Some(if std::path::MAIN_SEPARATOR == '/' { rel.to_string() } else { rel.replace('\\', "/") })
}

fn manifest_language(path: &str) -> Option<&'static dyn Language> {
    let name = path.rsplit('/').next()?;
    languages().iter().copied().find(|language| language.manifests().contains(&name))
}

fn is(found: Option<&dyn Language>, language: &dyn Language) -> bool {
    found.is_some_and(|found| found.name() == language.name())
}

/// Has every source file read by its language, in parallel. The result
/// keeps the order of `tree.sources`, so it does not depend on thread
/// scheduling, but the markers (see [`SourceFile::marker`]) come last:
/// resolution needs them, the graph leaves them out.
pub fn parse_all(tree: &Tree) -> Vec<SourceFile> {
    parse_paths(&tree.root, &tree.sources, (!tree.with_tests).then_some(&tree.tests))
}

/// Has the test files of the tree read the same way as its sources.
pub fn parse_tests(tree: &Tree) -> Vec<SourceFile> {
    parse_paths(&tree.root, &tree.tests, None)
}

fn parse_paths(root: &Path, paths: &[String], tests: Option<&[String]>) -> Vec<SourceFile> {
    let mut files: Vec<SourceFile> = paths
        .par_iter()
        .map(|relative| {
            let absolute = root.join(relative);
            let mut file = match (language_of(&absolute), std::fs::read(&absolute)) {
                (Some(language), Ok(bytes)) => {
                    language.decode(&bytes).map(|text| language.parse(&absolute, &text)).unwrap_or_default()
                }
                // Unreadable: the file exists but imports nothing.
                _ => SourceFile::default(),
            };
            file.path = relative.clone();
            file.marker |= language_of(&absolute)
                .and_then(|language| language.described_by(relative))
                .is_some_and(|module| paths.binary_search(&module).is_ok());
            file
        })
        .collect();
    for described in 0..files.len() {
        if !files[described].runs_description {
            continue;
        }
        let description = files.iter().position(|file| {
            file.marker
                && language_of(file.path.as_ref()).and_then(|language| language.described_by(&file.path)).as_ref()
                    == Some(&files[described].path)
        });
        if let Some(description) = description {
            let imports = std::mem::take(&mut files[description].imports);
            files[described].imports.extend(imports.into_iter().map(|import| Import { lazy: true, lines: Vec::new(), ..import }));
        }
    }
    for language in languages() {
        language.settle(&mut files, tests);
    }
    files.sort_by(|a, b| a.marker.cmp(&b.marker).then_with(|| a.path.cmp(&b.path)));
    files
}
