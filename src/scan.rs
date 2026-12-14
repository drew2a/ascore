//! Finds the source files of a tree and reads each one's imports and exports.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use ignore::overrides::OverrideBuilder;
use ignore::{WalkBuilder, WalkState};
use oxc_allocator::Allocator;
use oxc_ast::ast::{
    Argument, CallExpression, Declaration, ExportDefaultDeclarationKind, Expression,
    ImportOrExportKind, Statement,
};
use oxc_ast_visit::{walk, Visit};
use oxc_parser::Parser;
use oxc_span::SourceType;
use rayon::prelude::*;

use crate::config::{Options, SOURCE_EXTENSIONS};

/// One `import`, `export … from`, `import()` or `require()` of a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Import {
    pub specifier: String,
    /// `import type …`: erased by the compiler, so it cannot form a runtime cycle.
    pub type_only: bool,
}

#[derive(Debug, Clone, Default)]
pub struct SourceFile {
    /// Path relative to the scanned root, with `/` separators.
    pub path: String,
    pub imports: Vec<Import>,
    /// Exported declarations, and how many of them are pure contracts
    /// (interfaces, type aliases, abstract classes) — Martin's abstractness.
    pub exports: u32,
    pub abstract_exports: u32,
}

/// The files of a tree, sorted by path, and the `package.json` files found
/// on the way (they name the workspace packages).
pub struct Tree {
    pub root: PathBuf,
    pub sources: Vec<String>,
    pub package_jsons: Vec<String>,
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
            let mut batch = Batch { found: &found, sources: Vec::new(), package_jsons: Vec::new() };
            let root = &root;
            Box::new(move |entry: Result<ignore::DirEntry, ignore::Error>| {
                if let Ok(entry) = entry {
                    if entry.file_type().is_some_and(|t| t.is_file()) {
                        if let Some(rel) = relative(root, entry.path()) {
                            if entry.file_name() == "package.json" {
                                batch.package_jsons.push(rel);
                            } else if is_source(entry.path()) {
                                batch.sources.push(rel);
                            }
                        }
                    }
                }
                if batch.sources.len() >= 256 {
                    batch.flush();
                }
                WalkState::Continue
            }) as Box<dyn FnMut(_) -> WalkState + Send>
        });
    let (mut sources, mut package_jsons) = found.into_inner().unwrap();
    sources.sort_unstable();
    package_jsons.sort_unstable();
    Ok(Tree { root, sources, package_jsons })
}

/// What one walker thread has found and not yet handed over. Threads collect
/// locally to keep the lock out of the hot path; dropping the batch (when the
/// walk ends) hands over the rest.
struct Batch<'a> {
    found: &'a Mutex<(Vec<String>, Vec<String>)>,
    sources: Vec<String>,
    package_jsons: Vec<String>,
}

impl Batch<'_> {
    fn flush(&mut self) {
        let mut found = self.found.lock().unwrap();
        found.0.append(&mut self.sources);
        found.1.append(&mut self.package_jsons);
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

fn is_source(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| SOURCE_EXTENSIONS.contains(&e))
}

/// Parses every source file in parallel. The result keeps the order of
/// `tree.sources`, so it does not depend on thread scheduling.
pub fn parse_all(tree: &Tree) -> Vec<SourceFile> {
    tree.sources
        .par_iter()
        .map_init(Allocator::default, |allocator, rel| {
            allocator.reset();
            let abs = tree.root.join(rel);
            let mut file = match std::fs::read_to_string(&abs) {
                Ok(text) => parse_source(allocator, &abs, &text),
                // Unreadable or not UTF-8: the file exists but imports nothing.
                Err(_) => SourceFile::default(),
            };
            file.path = rel.clone();
            file
        })
        .collect()
}

/// Reads the imports and exports of one file's text.
pub fn parse_source(allocator: &Allocator, path: &Path, text: &str) -> SourceFile {
    let source_type = SourceType::from_path(path).unwrap_or_default();
    let parsed = Parser::new(allocator, text, source_type).parse();
    let mut file = SourceFile::default();
    let mut add = |specifier: &str, type_only: bool| {
        match file.imports.iter_mut().find(|i| i.specifier == specifier) {
            // A module imported both for types and for values is a value import.
            Some(existing) => existing.type_only &= type_only,
            None => file.imports.push(Import { specifier: specifier.to_string(), type_only }),
        }
    };

    for (specifier, requests) in &parsed.module_record.requested_modules {
        add(specifier.as_str(), requests.iter().all(|r| r.is_type));
    }
    for dynamic in &parsed.module_record.dynamic_imports {
        if let Some(specifier) = string_literal(dynamic.module_request.source_text(text)) {
            add(specifier, false);
        }
    }
    if text.contains("require(") || text.contains("require (") {
        let mut requires = RequireCalls { specifiers: Vec::new() };
        requires.visit_program(&parsed.program);
        for specifier in requires.specifiers {
            add(&specifier, false);
        }
    }
    file.imports.sort_unstable_by(|a, b| a.specifier.cmp(&b.specifier));

    for statement in &parsed.program.body {
        match statement {
            Statement::ExportDeclaration(export) => match &export.declaration {
                Declaration::TSInterfaceDeclaration(_) | Declaration::TSTypeAliasDeclaration(_) => {
                    file.exports += 1;
                    file.abstract_exports += 1;
                }
                Declaration::ClassDeclaration(class) => {
                    file.exports += 1;
                    file.abstract_exports += u32::from(class.r#abstract);
                }
                Declaration::VariableDeclaration(variables) => {
                    file.exports += variables.declarations.len() as u32;
                }
                _ => file.exports += 1,
            },
            Statement::ExportNamedDeclaration(export) => {
                let count = export.specifiers.len() as u32;
                file.exports += count;
                if export.export_kind == ImportOrExportKind::Type {
                    file.abstract_exports += count;
                }
            }
            Statement::ExportDefaultDeclaration(export) => {
                file.exports += 1;
                if matches!(export.declaration, ExportDefaultDeclarationKind::TSInterfaceDeclaration(_)) {
                    file.abstract_exports += 1;
                }
            }
            _ => {}
        }
    }
    file
}

/// The content of a plain string literal (`'x'`, `"x"` or a template without
/// substitutions); `None` for a computed specifier, which cannot be resolved.
fn string_literal(source: &str) -> Option<&str> {
    let source = source.trim();
    let quote = source.chars().next()?;
    if source.len() < 2 || !matches!(quote, '\'' | '"' | '`') || !source.ends_with(quote) {
        return None;
    }
    let inner = &source[1..source.len() - 1];
    (!inner.contains(quote) && !inner.contains("${") && !inner.contains('\\')).then_some(inner)
}

struct RequireCalls {
    specifiers: Vec<String>,
}

impl<'a> Visit<'a> for RequireCalls {
    fn visit_call_expression(&mut self, call: &CallExpression<'a>) {
        if let Expression::Identifier(callee) = &call.callee {
            if callee.name == "require" && call.arguments.len() == 1 {
                match &call.arguments[0] {
                    Argument::StringLiteral(literal) => {
                        if let Some(value) = literal.value.as_str() {
                            self.specifiers.push(value.to_string());
                        }
                    }
                    Argument::TemplateLiteral(template) if template.expressions.is_empty() => {
                        if let Some(quasi) = template.quasis.first() {
                            self.specifiers.push(quasi.value.raw.to_string());
                        }
                    }
                    _ => {}
                }
            }
        }
        walk::walk_call_expression(self, call);
    }
}
