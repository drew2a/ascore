//! Turns import specifiers into edges between the files of the tree.

use std::collections::HashMap;
use std::path::Path;

use oxc_resolver::{AliasValue, ResolveError, ResolveOptions, Resolver, TsconfigDiscovery};
use rayon::prelude::*;

use crate::graph::Graph;
use crate::scan::{SourceFile, Tree};

/// What happened to the imports that did not become an edge.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ImportCounts {
    /// Imports of packages and built-ins, and of files outside the scanned set.
    pub external: u64,
    /// Relative imports that point at nothing scanned (assets, styles, JSON,
    /// excluded or missing files).
    pub unresolved_relative: u64,
}

/// Resolves every import the way TypeScript and Node do — relative paths,
/// `tsconfig.json` `paths`, `package.json` `imports`, index files, extension
/// swaps — but never through `node_modules`: whether dependencies happen to
/// be installed must not change the result.
pub fn build_graph(tree: &Tree, files: &[SourceFile]) -> (Graph, ImportCounts) {
    let index: HashMap<&str, u32> =
        files.iter().enumerate().map(|(i, f)| (f.path.as_str(), i as u32)).collect();
    let packages = workspace_packages(tree);
    let with_tsconfig = Resolver::new(resolve_options(tree, &packages, true));
    let plain = with_tsconfig.clone_with_options(resolve_options(tree, &packages, false));

    let per_file: Vec<(Vec<(u32, bool)>, ImportCounts)> = files
        .par_iter()
        .map(|file| {
            let abs = tree.root.join(&file.path);
            let mut targets: Vec<(u32, bool)> = Vec::new();
            let mut counts = ImportCounts::default();
            for import in &file.imports {
                let specifier = import.specifier.as_str();
                let resolved = match with_tsconfig.resolve_file(&abs, specifier) {
                    // A broken or unreachable tsconfig (for example one that
                    // extends a package that is not installed) must not lose
                    // the file's plain relative imports.
                    Err(e) if is_tsconfig_error(&e) => plain.resolve_file(&abs, specifier),
                    other => other,
                };
                let target = match resolved {
                    Ok(resolution) => lookup(&index, &tree.root, resolution.path()),
                    Err(_) => package_source_entry(&packages, specifier)
                        .and_then(|dir| ["./src/index", "./index"].into_iter().find_map(|entry| {
                            let resolution = plain.resolve(tree.root.join(dir), entry).ok()?;
                            lookup(&index, &tree.root, resolution.path())
                        })),
                };
                match target {
                    Some(target) => targets.push((target, import.type_only)),
                    None if specifier.starts_with('.') => counts.unresolved_relative += 1,
                    None => counts.external += 1,
                }
            }
            (targets, counts)
        })
        .collect();

    let mut edges: Vec<(u32, u32, bool)> = Vec::new();
    let mut counts = ImportCounts::default();
    for (from, (targets, file_counts)) in per_file.into_iter().enumerate() {
        counts.external += file_counts.external;
        counts.unresolved_relative += file_counts.unresolved_relative;
        for (to, type_only) in targets {
            edges.push((from as u32, to, type_only));
        }
    }
    let graph = Graph::new(
        files.iter().map(|f| f.path.clone()).collect(),
        edges,
        files.iter().map(|f| (f.exports, f.abstract_exports)).collect(),
    );
    (graph, counts)
}

fn lookup(index: &HashMap<&str, u32>, root: &Path, resolved: &Path) -> Option<u32> {
    let rel = resolved.strip_prefix(root).ok()?.to_str()?;
    if std::path::MAIN_SEPARATOR == '/' {
        index.get(rel).copied()
    } else {
        index.get(rel.replace('\\', "/").as_str()).copied()
    }
}

fn is_tsconfig_error(error: &ResolveError) -> bool {
    matches!(
        error,
        ResolveError::TsconfigNotFound(_)
            | ResolveError::TsconfigCircularExtend(_)
            | ResolveError::TsconfigSelfReference(_)
            | ResolveError::Json(_)
            | ResolveError::IOError(_)
    )
}

/// The packages of the tree itself: `(name, directory)` for every
/// `package.json` with a name, so that `import "@acme/ui"` between workspace
/// packages resolves without `node_modules` links.
fn workspace_packages(tree: &Tree) -> Vec<(String, String)> {
    let mut packages: Vec<(String, String)> = tree
        .package_jsons
        .par_iter()
        .filter_map(|rel| {
            let text = std::fs::read_to_string(tree.root.join(rel)).ok()?;
            let json: serde_json::Value = serde_json::from_str(&text).ok()?;
            let name = json.get("name")?.as_str()?.to_string();
            let dir = rel.strip_suffix("package.json")?.trim_end_matches('/').to_string();
            Some((name, dir))
        })
        .collect();
    // If two packages claim one name, the first path wins on every machine.
    packages.sort();
    packages.dedup_by(|later, earlier| later.0 == earlier.0);
    packages
}

/// The directory of the workspace package a bare specifier names exactly.
/// Used when the package's declared entry is build output that is not there.
fn package_source_entry<'a>(packages: &'a [(String, String)], specifier: &str) -> Option<&'a str> {
    packages.iter().find(|(name, _)| name == specifier).map(|(_, dir)| dir.as_str())
}

fn resolve_options(tree: &Tree, packages: &[(String, String)], tsconfig: bool) -> ResolveOptions {
    let strings = |items: &[&str]| items.iter().map(|s| (*s).to_string()).collect::<Vec<_>>();
    ResolveOptions {
        tsconfig: tsconfig.then_some(TsconfigDiscovery::Auto),
        alias: packages
            .iter()
            .map(|(name, dir)| {
                let dir = tree.root.join(dir).to_string_lossy().into_owned();
                (name.clone(), vec![AliasValue::Path(dir)])
            })
            .collect(),
        condition_names: strings(&["import", "require", "node", "default"]),
        extensions: strings(&[
            ".ts", ".tsx", ".d.ts", ".mts", ".cts", ".js", ".jsx", ".mjs", ".cjs",
        ]),
        // TypeScript sources import their siblings by the name of the emitted file.
        extension_alias: vec![
            (".js".into(), strings(&[".ts", ".tsx", ".js", ".jsx"])),
            (".jsx".into(), strings(&[".tsx", ".jsx"])),
            (".mjs".into(), strings(&[".mts", ".mjs"])),
            (".cjs".into(), strings(&[".cts", ".cjs"])),
        ],
        main_fields: strings(&["source", "module", "main"]),
        // No `node_modules` lookup at all: see `build_graph`.
        modules: Vec::new(),
        symlinks: false,
        builtin_modules: true,
        ..ResolveOptions::default()
    }
}
