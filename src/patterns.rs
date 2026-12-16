//! Path patterns in `.gitignore` syntax, the syntax `exclude` uses, matched
//! against paths relative to the scanned root.

use std::path::Path;

use ignore::gitignore::{Gitignore, GitignoreBuilder};

/// A set of patterns; a path matches when any of them matches it or one of
/// its parent directories.
pub struct Patterns(Gitignore);

impl Patterns {
    /// `what` names the setting in the error for a pattern that does not parse.
    pub fn new<S: AsRef<str>>(patterns: &[S], what: &str) -> Result<Self, String> {
        let mut builder = GitignoreBuilder::new("");
        for pattern in patterns {
            let pattern = pattern.as_ref();
            builder
                .add_line(None, pattern)
                .map_err(|e| format!("bad {what} pattern {pattern:?}: {e}"))?;
        }
        builder.build().map(Self).map_err(|e| e.to_string())
    }

    pub fn matches(&self, path: &str) -> bool {
        self.0.matched_path_or_any_parents(Path::new(path), false).is_ignore()
    }
}
