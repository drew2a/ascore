//! Finds the source files of a tree and has each one's language read it.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use ignore::overrides::OverrideBuilder;
use ignore::{WalkBuilder, WalkState};
use rayon::prelude::*;

use crate::config::Options;
use crate::lang::{SourceFile, language_of, languages};

/// The files of a tree, sorted by path: the sources of every supported
/// language, and the manifest files their resolvers asked for.
pub struct Tree {
    pub root: PathBuf,
    pub sources: Vec<String>,
    pub manifests: Vec<String>,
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

    let mut overrides = OverrideBuilder::new(&root);
    for pattern in options.exclude_patterns() {
        // An override that starts with `!` excludes; a plain one would turn
        // the whole set into an allow-list.
        overrides
            .add(&format!("!{pattern}"))
            .map_err(|e| format!("bad exclude pattern {pattern:?}: {e}"))?;
    }
    let overrides = overrides.build().map_err(|e| e.to_string())?;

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
            let root = &root;
            Box::new(move |entry: Result<ignore::DirEntry, ignore::Error>| {
                if let Ok(entry) = entry
                    && entry.file_type().is_some_and(|t| t.is_file())
                    && let Some(rel) = relative(root, entry.path())
                {
                    if is_manifest(&entry) {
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
    sources.sort_unstable();
    manifests.sort_unstable();
    Ok(Tree { root, sources, manifests })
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

fn is_manifest(entry: &ignore::DirEntry) -> bool {
    let name = entry.file_name();
    languages().iter().any(|language| language.manifests().iter().any(|m| name == *m))
}

/// Has every source file read by its language, in parallel. The result
/// keeps the order of `tree.sources`, so it does not depend on thread
/// scheduling.
pub fn parse_all(tree: &Tree) -> Vec<SourceFile> {
    tree.sources
        .par_iter()
        .map(|relative| {
            let absolute = tree.root.join(relative);
            let mut file = match (language_of(&absolute), std::fs::read_to_string(&absolute)) {
                (Some(language), Ok(text)) => language.parse(&absolute, &text),
                // Unreadable or not UTF-8: the file exists but imports nothing.
                _ => SourceFile::default(),
            };
            file.path = relative.clone();
            file
        })
        .collect()
}
