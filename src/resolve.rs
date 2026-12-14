//! Turns the imports of the parsed files into the edges of the graph.

use rayon::prelude::*;

use crate::graph::Graph;
use crate::lang::{Project, Resolved, Resolver, SourceFile, language_of, languages};
use crate::scan::Tree;

/// What happened to the imports that did not become an edge.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ImportCounts {
    /// Imports of libraries and built-ins, and of files outside the scanned set.
    pub external: u64,
    /// Local imports that point at nothing scanned (assets, styles, data,
    /// excluded or missing files).
    pub unresolved_relative: u64,
}

/// Resolves every import with the resolver of the importing file's language.
/// Files are resolved in parallel and collected in file order, so the graph
/// does not depend on thread scheduling.
pub fn build_graph(tree: &Tree, files: &[SourceFile]) -> (Graph, ImportCounts) {
    let project = Project::new(&tree.root, files, &tree.manifests);
    // One resolver per language, in the order of `languages()`; a file finds
    // its own through its language's name.
    let resolvers: Vec<(&str, Box<dyn Resolver + '_>)> = languages()
        .iter()
        .map(|language| (language.name(), language.resolver(&project)))
        .collect();

    let per_file: Vec<(Vec<(u32, bool)>, ImportCounts)> = files
        .par_iter()
        .map(|file| {
            let mut targets: Vec<(u32, bool)> = Vec::new();
            let mut counts = ImportCounts::default();
            let resolver = language_of(file.path.as_ref()).and_then(|language| {
                resolvers.iter().find(|(name, _)| *name == language.name()).map(|(_, r)| r)
            });
            let Some(resolver) = resolver else { return (targets, counts) };
            for import in &file.imports {
                match resolver.resolve(file, import) {
                    Resolved::File(target) => targets.push((target, import.type_only)),
                    Resolved::External => counts.external += 1,
                    Resolved::Missing => counts.unresolved_relative += 1,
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
