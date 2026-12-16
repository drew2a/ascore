//! Turns the imports of the parsed files into the edges of the graph.

use std::collections::BTreeSet;

use rayon::prelude::*;

use crate::graph::{EdgeKind, Graph};
use crate::lang::{Import, Project, Resolved, Resolver, SourceFile, language_of, languages};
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

/// What the imports of the scanned files and of the test files take from
/// each scanned file, by file number.
#[derive(Debug, Clone, Default)]
pub struct Usage {
    /// Some import takes every export of the file.
    pub whole: Vec<bool>,
    /// The export names that imports name.
    pub names: Vec<BTreeSet<String>>,
}

/// Resolves every import with the resolver of the importing file's language.
/// Files are resolved in parallel and collected in file order, so the graph
/// does not depend on thread scheduling. The test files, when given, are
/// resolved the same way, but only to find out what they use: they add no
/// edge and no count.
///
/// The files that only mark a package must be the last ones. An import of one
/// is resolved, so that it is not taken for another module or a library, and
/// then makes no edge. The graph holds the files before them.
pub fn build_graph(
    tree: &Tree,
    files: &[SourceFile],
    tests: Option<&[SourceFile]>,
) -> (Graph, ImportCounts, Usage) {
    let nodes = files.partition_point(|file| !file.marker);
    let project = Project::new(&tree.root, files, &tree.manifests);
    // One resolver per language, in the order of `languages()`; a file finds
    // its own through its language's name.
    let resolvers: Vec<(&str, Box<dyn Resolver + '_>)> = languages()
        .iter()
        .map(|language| (language.name(), language.resolver(&project)))
        .collect();

    let per_file: Vec<_> = files.par_iter().map(|file| resolve_file(&resolvers, file)).collect();
    let per_test: Vec<_> = tests.unwrap_or_default().par_iter().map(|file| resolve_file(&resolvers, file)).collect();

    let mut edges: Vec<(u32, u32, EdgeKind)> = Vec::new();
    let mut counts = ImportCounts::default();
    let mut usage = Usage { whole: vec![false; files.len()], names: vec![BTreeSet::new(); files.len()] };
    let mut take = |from: Option<usize>, to: u32, whole: bool, import: &Import| {
        // A file using its own exports is no use to anyone else.
        if from == Some(to as usize) {
            return;
        }
        if whole {
            usage.whole[to as usize] = true;
        } else {
            usage.names[to as usize].extend(import.names.iter().cloned());
        }
    };
    for (from, (targets, file_counts)) in per_file.into_iter().enumerate() {
        counts.external += file_counts.external;
        counts.unresolved_relative += file_counts.unresolved_relative;
        for (to, kind, whole, import) in targets {
            take(Some(from), to, whole, import);
            if (to as usize) < nodes {
                edges.push((from as u32, to, kind));
            }
        }
    }
    for (targets, _) in per_test {
        for (to, _, whole, import) in targets {
            take(None, to, whole, import);
        }
    }
    let graph = Graph::new(
        files[..nodes].iter().map(|f| f.path.clone()).collect(),
        edges,
        files[..nodes].iter().map(|f| (f.exports, f.abstract_exports)).collect(),
    );
    (graph, counts, usage)
}

type Resolvers<'a> = [(&'a str, Box<dyn Resolver + 'a>)];

/// The scanned files one file imports, each with the import that leads to
/// it, and what became of the imports that lead nowhere.
fn resolve_file<'f>(
    resolvers: &Resolvers,
    file: &'f SourceFile,
) -> (Vec<(u32, EdgeKind, bool, &'f Import)>, ImportCounts) {
    let mut targets = Vec::new();
    let mut counts = ImportCounts::default();
    let resolver = language_of(file.path.as_ref()).and_then(|language| {
        resolvers.iter().find(|(name, _)| *name == language.name()).map(|(_, r)| r)
    });
    let Some(resolver) = resolver else { return (targets, counts) };
    for import in &file.imports {
        match resolver.resolve(file, import) {
            Resolved::File(target) => targets.push((target, resolver.edge_kind(file, import), resolver.takes_whole(file, import, target), import)),
            Resolved::External => counts.external += 1,
            Resolved::Missing => counts.unresolved_relative += 1,
        }
    }
    (targets, counts)
}
