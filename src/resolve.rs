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
/// The markers (see [`SourceFile::marker`]) must be the last files. An import
/// of one is resolved, so that it is not taken for another module or a library,
/// and then makes no edge, and neither do its own imports. The graph holds the
/// files before them.
pub fn build_graph(
    tree: &Tree,
    files: &[SourceFile],
    tests: Option<&[SourceFile]>,
) -> (Graph, ImportCounts, Usage) {
    let nodes = files.partition_point(|file| !file.marker);
    let project = Project::new(&tree.root, files, &tree.manifests, &tree.links);
    let resolvers = resolvers(&project);

    let per_file: Vec<_> = files.par_iter().map(|file| resolve_file(&resolvers, file)).collect();
    let per_test: Vec<_> = tests.unwrap_or_default().par_iter().map(|file| resolve_file(&resolvers, file)).collect();

    let mut edges: Vec<(u32, u32, EdgeKind)> = Vec::new();
    let mut package_edges = Vec::new();
    let mut enclosing = Vec::new();
    let mut counts = ImportCounts::default();
    let mut usage = Usage { whole: vec![false; files.len()], names: vec![BTreeSet::new(); files.len()] };
    // Files of one package use each other, which no import shows.
    for (file, resolved) in per_file.iter().enumerate() {
        usage.whole[file] = resolved.shares_package;
    }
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
    let in_graph = |file: &u32| (*file as usize) < nodes;
    for (from, file) in per_file.into_iter().enumerate() {
        counts.external += file.counts.external;
        counts.unresolved_relative += file.counts.unresolved_relative;
        if from < nodes {
            package_edges.extend(
                file.passes.into_iter().filter(|(to, _)| in_graph(to)).map(|(to, kind)| (from as u32, to, kind)),
            );
            enclosing.push(file.enclosing.into_iter().filter(in_graph).collect());
        }
        for (to, kind, whole, import) in file.targets {
            take(Some(from), to, whole, import);
            if from < nodes && in_graph(&to) && !import.test {
                edges.push((from as u32, to, kind));
            }
        }
    }
    for file in per_test {
        for (to, _, whole, import) in file.targets {
            take(None, to, whole, import);
        }
    }
    let mut graph = Graph::new(
        files[..nodes].iter().map(|f| f.path.clone()).collect(),
        edges,
        files[..nodes].iter().map(|f| (f.exports, f.abstract_exports)).collect(),
    );
    graph.package_edges = package_edges;
    graph.enclosing = enclosing;
    (graph, counts, usage)
}

type Resolvers<'a> = [(&'a str, Box<dyn Resolver + 'a>)];

/// One resolver per language, in the order of `languages()`; a file finds its
/// own through its language's name.
fn resolvers<'a>(project: &'a Project<'a>) -> Vec<(&'a str, Box<dyn Resolver + 'a>)> {
    languages().iter().map(|language| (language.name(), language.resolver(project))).collect()
}

fn resolver_of<'r>(resolvers: &'r Resolvers, file: &SourceFile) -> Option<&'r dyn Resolver> {
    let language = language_of(file.path.as_ref())?;
    resolvers.iter().find(|(name, _)| *name == language.name()).map(|(_, resolver)| &**resolver)
}

/// An import as it stands in a file, with the files of the graph it runs.
#[derive(Debug, Clone)]
pub struct WrittenImport {
    pub from: u32,
    /// The imported file, or `None` when it is not a file of the graph and
    /// only its packages are.
    pub to: Option<u32>,
    pub kind: EdgeKind,
    /// The packages it runs on the way (see [`Graph::package_edges`]).
    pub passes: Vec<u32>,
    pub specifier: String,
    pub lines: Vec<u32>,
}

/// The imports behind the edges and package edges of the graph, in file order.
/// The graph does not keep them, because only the findings need them.
pub fn written_imports(tree: &Tree, files: &[SourceFile]) -> Vec<WrittenImport> {
    let nodes = files.partition_point(|file| !file.marker);
    let project = Project::new(&tree.root, files, &tree.manifests, &tree.links);
    let resolvers = resolvers(&project);
    let read = |(from, file): (usize, &SourceFile)| -> Vec<WrittenImport> {
        let Some(resolver) = resolver_of(&resolvers, file) else { return Vec::new() };
        let in_graph = |target: &u32| (*target as usize) < nodes && *target as usize != from;
        file.imports
            .iter()
            .filter(|import| !import.test)
            .flat_map(|import| {
                let resolved = resolver.resolve(file, import);
                // An import that names a package runs every file of it, as `resolve_file` has it.
                let (first, companions) = match resolved {
                    Resolved::File(target) => (Some(target), resolver.companions(file, import, target)),
                    Resolved::External | Resolved::Missing => (None, Vec::new()),
                };
                let kind = resolver.edge_kind(file, import);
                let written = |to: Option<u32>, passes: Vec<u32>| WrittenImport {
                    from: from as u32,
                    to: to.filter(in_graph),
                    kind,
                    passes,
                    specifier: import.specifier.clone(),
                    lines: import.lines.clone(),
                };
                let passes = resolver.passes(file, import).into_iter().filter(in_graph).collect();
                std::iter::once(written(first, passes))
                    .chain(companions.into_iter().map(|companion| written(Some(companion), Vec::new())))
                    .filter(|import| import.to.is_some() || !import.passes.is_empty())
                    .collect::<Vec<_>>()
            })
            .collect()
    };
    files[..nodes].par_iter().enumerate().flat_map_iter(read).collect()
}

/// What the resolver of its language says about one file.
#[derive(Default)]
struct ResolvedFile<'f> {
    /// The scanned files it imports, each with the import that leads to it.
    targets: Vec<(u32, EdgeKind, bool, &'f Import)>,
    /// What became of the imports that lead nowhere.
    counts: ImportCounts,
    passes: Vec<(u32, EdgeKind)>,
    enclosing: Vec<u32>,
    shares_package: bool,
}

fn resolve_file<'f>(resolvers: &Resolvers, file: &'f SourceFile) -> ResolvedFile<'f> {
    let mut out = ResolvedFile::default();
    let Some(resolver) = resolver_of(resolvers, file) else { return out };
    out.enclosing = resolver.enclosing(file);
    out.shares_package = resolver.shares_package(file);
    for import in &file.imports {
        let kind = resolver.edge_kind(file, import);
        out.passes.extend(resolver.passes(file, import).into_iter().map(|passed| (passed, kind)));
        match resolver.resolve(file, import) {
            Resolved::File(target) => {
                let whole = resolver.takes_whole(file, import, target);
                out.targets.push((target, kind, whole, import));
                for companion in resolver.companions(file, import, target) {
                    out.targets.push((companion, kind, whole, import));
                }
            }
            _ if import.test => {}
            Resolved::External => out.counts.external += 1,
            Resolved::Missing => out.counts.unresolved_relative += 1,
        }
    }
    out
}
