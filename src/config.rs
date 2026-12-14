//! What to scan: the default exclusions, `ascore.toml`, and command-line overrides.

use std::path::Path;

use serde::Deserialize;

use crate::lang::languages;

/// Paths that are never architecture in any language: third-party code
/// kept in the tree, build output and generated code. Patterns use
/// `.gitignore` syntax. Each language adds its own (see `Language`).
pub const DEFAULT_EXCLUDES: &[&str] = &[
    "vendor",
    "dist",
    "build",
    "out",
    "coverage",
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
    pub compare: CompareConfig,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompareConfig {
    pub margin: Option<i64>,
    pub allow_new_cycles: Option<bool>,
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
        self
    }

    /// Every exclusion pattern in force, in `.gitignore` syntax.
    pub fn exclude_patterns(&self) -> Vec<String> {
        let mut patterns: Vec<String> = Vec::new();
        let mut add = |list: &[&str]| patterns.extend(list.iter().map(|s| (*s).to_string()));
        if !self.no_default_excludes {
            add(DEFAULT_EXCLUDES);
            languages().iter().for_each(|language| add(language.default_excludes()));
            if !self.include_tests {
                add(TEST_EXCLUDES);
                languages().iter().for_each(|language| add(language.test_excludes()));
            }
        }
        patterns.extend(self.exclude.iter().cloned());
        patterns
    }
}
