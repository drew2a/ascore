//! What to scan: the default exclusions, `ascore.toml`, and command-line overrides.

use std::path::Path;

use serde::Deserialize;

use crate::lang::{languages, Language};

/// Paths that are never architecture in any language: third-party code
/// kept in the tree and generated code. Patterns use `.gitignore` syntax.
/// Each language adds its own (see `Language`).
pub const DEFAULT_EXCLUDES: &[&str] = &[
    "vendor",
    "*.generated.*",
    "*.gen.*",
    "__generated__",
];

/// Test code in any language, excluded unless `include_tests` is set: tests
/// import the whole application on purpose, which is not a statement about
/// its architecture. Each language adds its own conventions.
pub const TEST_EXCLUDES: &[&str] = &["test", "tests", "e2e", "fixtures"];

/// The default for `compare --margin`, in points of the 0–10000 score.
pub const DEFAULT_MARGIN: i64 = 25;

#[derive(Debug, Clone, Default)]
pub struct Options {
    /// Extra exclusions in `.gitignore` syntax, relative to the scanned root.
    pub exclude: Vec<String>,
    pub include_tests: bool,
    pub no_default_excludes: bool,
    /// Files nothing imports by design, in `.gitignore` syntax.
    pub entries: Vec<String>,
    /// Parts of the tree that may not be imported from outside themselves.
    pub packages: Vec<String>,
    /// Lowest layer first.
    pub layers: Vec<Layer>,
}

/// A named group of paths in the layer order of `ascore.toml`.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Layer {
    pub name: String,
    pub paths: Vec<String>,
}

/// The optional `ascore.toml` at the root of the scanned directory.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileConfig {
    #[serde(default)]
    pub exclude: Vec<String>,
    pub include_tests: Option<bool>,
    pub default_excludes: Option<bool>,
    #[serde(default)]
    pub entries: Vec<String>,
    #[serde(default)]
    pub packages: Vec<String>,
    #[serde(default)]
    pub layers: Vec<Layer>,
    #[serde(default)]
    pub compare: CompareConfig,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompareConfig {
    pub margin: Option<i64>,
    pub allow_new_cycles: Option<bool>,
    pub allow_new_violations: Option<bool>,
}

impl FileConfig {
    /// Reads `<root>/ascore.toml`; a missing file is an empty configuration.
    pub fn load(root: &Path) -> Result<Self, String> {
        let path = root.join("ascore.toml");
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(format!("cannot read {}: {e}", path.display())),
        };
        toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
    }
}

impl Options {
    /// Command-line options on top of the root's `ascore.toml`: exclusions
    /// add up, a command-line switch wins over the file.
    pub fn merged_with(mut self, file: &FileConfig) -> Self {
        let mut exclude = file.exclude.clone();
        exclude.append(&mut self.exclude);
        self.exclude = exclude;
        self.include_tests = self.include_tests || file.include_tests.unwrap_or(false);
        self.no_default_excludes =
            self.no_default_excludes || file.default_excludes == Some(false);
        self.entries = file.entries.clone();
        self.packages = file.packages.clone();
        self.layers = file.layers.clone();
        self
    }

    /// Every exclusion in force except the built-in test ones: what the walk
    /// of the tree prunes.
    pub fn walk_exclude_patterns(&self) -> Vec<String> {
        let mut patterns = self.default_exclude_patterns();
        patterns.extend(self.exclude.iter().cloned());
        patterns
    }

    /// The built-in exclusions of dependencies, build output and generated code.
    fn default_exclude_patterns(&self) -> Vec<String> {
        let mut patterns: Vec<String> = Vec::new();
        if !self.no_default_excludes {
            patterns.extend(DEFAULT_EXCLUDES.iter().map(|s| (*s).to_string()));
            for language in languages() {
                patterns.extend(language.default_excludes().iter().map(|s| (*s).to_string()));
            }
        }
        patterns
    }

    /// The built-in test exclusions; empty when tests are scanned or the
    /// built-in lists are off. The files they keep out of the scan are still
    /// read for what they import (see `scan::walk_tree`).
    pub fn test_exclude_patterns(&self) -> Vec<String> {
        let mut patterns: Vec<String> = Vec::new();
        if !self.no_default_excludes && !self.include_tests {
            patterns.extend(TEST_EXCLUDES.iter().map(|s| (*s).to_string()));
            for language in languages() {
                patterns.extend(language.test_excludes().iter().map(|s| (*s).to_string()));
            }
        }
        patterns
    }

    /// The built-in exclusions for the files of one language only.
    pub fn own_exclude_patterns(&self, language: &dyn Language) -> &'static [&'static str] {
        if self.no_default_excludes { &[] } else { language.own_excludes() }
    }

    /// The built-in test exclusions for the files of one language only.
    pub fn own_test_exclude_patterns(&self, language: &dyn Language) -> &'static [&'static str] {
        if self.no_default_excludes || self.include_tests { &[] } else { language.own_test_excludes() }
    }
}
