//! The seam between a programming language and the language-independent
//! rest: a language says which files are its sources, reads the imports and
//! exports of one, and resolves an import to a file. The graph, the metrics
//! and the report never look at source text.
//!
//! To add a language: implement [`Language`] in a new module and list it in
//! [`languages`].

mod component;
pub mod ecmascript;
pub mod go;
mod interface;
pub mod python;
pub mod rust;

use std::path::Path;

pub use interface::*;

/// Every supported language. The order is fixed: it decides nothing but
/// must not change between runs.
pub fn languages() -> &'static [&'static dyn Language] {
    &[&ecmascript::Ecmascript, &python::Python, &rust::Rust, &go::Go]
}

/// The language that owns a file, by its extension.
pub fn language_of(path: &Path) -> Option<&'static dyn Language> {
    let extension = path.extension()?.to_str()?;
    languages().iter().copied().find(|language| language.extensions().contains(&extension))
}
