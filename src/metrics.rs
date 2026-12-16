//! The sub-metrics and the one number they add up to.
//!
//! Every sub-metric is a value between 0 (worst) and 1 (best) that moves
//! smoothly when a file or an import is added, so a small change to the code
//! is a small change to the score. The formulas and the reasons for them are
//! in the README.

use std::collections::BTreeMap;
use std::path::Path;

use crate::boundaries;
use crate::dead_code;
use crate::graph::{
    chain_lengths, components, condensation, log2_interpolated, transitive_dependencies, EdgeKind,
    Graph,
};
use crate::lang::language_of;
use crate::report::{CompleteLists, Counts, CycleGroup, FileCount, Findings, Metric, Metrics, Offenders, Package, Report};
use crate::resolve::ImportCounts;

/// Bump when the formula changes: scores of different versions do not compare.
pub const SCORE_VERSION: u32 = 5;

pub const WEIGHT_ACYCLICITY: f64 = 0.22;
pub const WEIGHT_MODULARITY: f64 = 0.17;
pub const WEIGHT_COUPLING: f64 = 0.17;
pub const WEIGHT_FAN_OUT: f64 = 0.13;
/// Depth is reported for information and does not count: untangling a cycle
/// group can make the longest chain longer.
pub const WEIGHT_DEPTH: f64 = 0.0;
pub const WEIGHT_MAIN_SEQUENCE: f64 = 0.09;
pub const WEIGHT_BOUNDARIES: f64 = 0.11;
pub const WEIGHT_DEAD_CODE: f64 = 0.11;

/// Imports of other files a single file may have before the rest counts
/// against the score.
pub const FAN_OUT_BUDGET: u32 = 15;

/// How many entries each "worst offenders" list keeps.
const OFFENDERS: usize = 10;
/// How many files of one cycle group are listed.
const CYCLE_FILES: usize = 50;

/// Scores a dependency graph alone: nothing is known of boundary rules or
/// dead code.
pub fn score(graph: &Graph, imports: ImportCounts) -> Report {
    score_with(graph, imports, &Findings::default())
}

/// Scores a dependency graph together with its boundary and dead-code findings.
pub fn score_with(graph: &Graph, imports: ImportCounts, findings: &Findings) -> Report {
    let n = graph.len();
    let all = graph.successors(EdgeKind::Marked);
    let runtime = graph.loaded(EdgeKind::Value);
    let potential = graph.loaded(EdgeKind::Unmarked);

    let mut fan_out = vec![0u32; n];
    let mut fan_in = vec![0u32; n];
    for &(from, to, _) in &graph.edges {
        fan_out[from as usize] += 1;
        fan_in[to as usize] += 1;
    }
    let connected = (0..n).filter(|&i| fan_out[i] + fan_in[i] > 0).count();
    let edges = graph.edges.len();

    let mut counts = Counts {
        files: n as u64,
        connected_files: connected as u64,
        orphans: (n - connected) as u64,
        edges: edges as u64,
        type_only_edges: graph.edges.iter().filter(|e| e.2 >= EdgeKind::Unmarked).count() as u64,
        unmarked_type_only_edges: graph.edges.iter().filter(|e| e.2 == EdgeKind::Unmarked).count() as u64,
        external_imports: imports.external,
        unresolved_relative_imports: imports.unresolved_relative,
        ..Counts::default()
    };
    for path in &graph.paths {
        if let Some(language) = language_of(Path::new(path)) {
            *counts.languages.entry(language.name().to_string()).or_default() += 1;
        }
    }
    // Main sequence counts by the share of the files it means something for.
    let with_abstractness = graph
        .paths
        .iter()
        .filter(|path| language_of(Path::new(path)).is_none_or(|language| language.has_abstractness()))
        .count();
    let weight_main_sequence = round6(WEIGHT_MAIN_SEQUENCE * with_abstractness as f64 / n.max(1) as f64);
    let mut offenders = Offenders::default();
    let mut complete = CompleteLists {
        boundary_violations: findings.boundaries.clone().unwrap_or_default(),
        ..CompleteLists::default()
    };

    let acyclicity = acyclicity(graph, &runtime, &potential, connected, &mut counts, &mut offenders, &mut complete);
    let (coupling, depth) = layering(graph, &all, connected, &mut counts, &mut offenders);
    let fan_out_score = fan_out_metric(graph, &fan_out, &fan_in, &mut counts, &mut offenders);
    let modularity = modularity(graph, &mut counts);
    let main_sequence = main_sequence(graph, &mut counts, &mut offenders);
    let boundaries = boundaries::metric(graph, findings, &mut counts, &mut offenders);
    let dead_code = dead_code::metric(graph, findings, &mut counts, &mut offenders);

    let metrics = Metrics {
        acyclicity: Metric { score: acyclicity.map(round6), weight: WEIGHT_ACYCLICITY },
        modularity: Metric { score: modularity.map(round6), weight: WEIGHT_MODULARITY },
        coupling: Metric { score: coupling.map(round6), weight: WEIGHT_COUPLING },
        fan_out: Metric { score: fan_out_score.map(round6), weight: WEIGHT_FAN_OUT },
        depth: Metric { score: depth.map(round6), weight: WEIGHT_DEPTH },
        main_sequence: Metric { score: main_sequence.map(round6), weight: weight_main_sequence },
        boundaries: Metric { score: boundaries.map(round6), weight: WEIGHT_BOUNDARIES },
        dead_code: Metric { score: dead_code.map(round6), weight: WEIGHT_DEAD_CODE },
    };
    Report {
        ascore: env!("CARGO_PKG_VERSION").to_string(),
        score_version: SCORE_VERSION,
        score: (connected > 0 && connected * 2 >= n).then(|| total(&metrics)),
        metrics,
        counts,
        offenders,
        complete: Some(complete),
    }
}

/// The weighted mean of the sub-metrics that could be measured, as 0–10000.
pub fn total(metrics: &Metrics) -> u32 {
    let parts = [
        &metrics.acyclicity,
        &metrics.modularity,
        &metrics.coupling,
        &metrics.fan_out,
        &metrics.depth,
        &metrics.main_sequence,
        &metrics.boundaries,
        &metrics.dead_code,
    ];
    let mut sum = 0.0;
    let mut weight = 0.0;
    for metric in parts {
        if let Some(score) = metric.score {
            sum += score * metric.weight;
            weight += metric.weight;
        }
    }
    if weight == 0.0 {
        return 0;
    }
    (sum / weight * 10_000.0).round() as u32
}

/// Rounded to six decimals so the JSON is identical on every platform.
pub fn round6(value: f64) -> f64 {
    (value * 1e6).round() / 1e6
}

/// The mean of two scores `1 − sqrt(files in cycles / connected files)`: one
/// over value imports, one over value imports plus lazy and unmarked type-only
/// ones. A cycle through a lazy import does not exist while the files load.
/// A cycle that exists only through imports used as types does not exist at
/// run time, but becomes real the day a name is used as a value; so an
/// unmarked or lazy one costs half and one written `import type` costs nothing.
///
/// The square root makes the first cycles cost the most: going from none to
/// a few is the architectural event, a tangle growing by one more file less so.
fn acyclicity(
    graph: &Graph,
    runtime: &[Vec<u32>],
    potential: &[Vec<u32>],
    connected: usize,
    counts: &mut Counts,
    offenders: &mut Offenders,
    complete: &mut CompleteLists,
) -> Option<f64> {
    let path = |&file: &u32| graph.paths[file as usize].clone();
    let sccs = components(runtime);
    let mut edges_inside = vec![0u64; sccs.members.len()];
    for (from, targets) in runtime.iter().enumerate() {
        for &to in targets {
            if sccs.of[from] == sccs.of[to as usize] {
                edges_inside[sccs.of[from] as usize] += 1;
            }
        }
    }
    let mut groups: Vec<CycleGroup> = Vec::new();
    for (c, members) in sccs.members.iter().enumerate() {
        if members.len() < 2 {
            continue;
        }
        let cycles = edges_inside[c] + 1 - members.len() as u64;
        counts.cycles += cycles;
        counts.cycle_groups += 1;
        counts.files_in_cycles += members.len() as u64;
        groups.push(CycleGroup {
            size: members.len() as u64,
            cycles,
            files: members.iter().take(CYCLE_FILES).map(path).collect(),
        });
        complete.files_in_cycles.extend(members.iter().map(path));
    }
    groups.sort_by(|a, b| b.size.cmp(&a.size).then_with(|| a.files.cmp(&b.files)));
    groups.truncate(OFFENDERS);
    offenders.cycles = groups;

    let potential_cycles: Vec<Vec<u32>> =
        components(potential).members.into_iter().filter(|members| members.len() > 1).collect();
    counts.files_in_potential_cycles = potential_cycles.iter().map(|members| members.len() as u64).sum();
    complete.files_in_potential_cycles = potential_cycles.iter().flatten().map(path).collect();
    // A package edge can put a file without any other edge on a cycle. Such a
    // file takes part in the graph here, or the share could pass 1.
    let mut has_edge = vec![false; graph.len()];
    for &(from, to, _) in &graph.edges {
        has_edge[from as usize] = true;
        has_edge[to as usize] = true;
    }
    let connected = connected + potential_cycles.iter().flatten().filter(|&&file| !has_edge[file as usize]).count();
    (connected > 0).then(|| {
        let share = |files: u64| (files as f64 / connected as f64).sqrt();
        1.0 - (share(counts.files_in_cycles) + share(counts.files_in_potential_cycles)) / 2.0
    })
}

/// Coupling and depth, both from how far dependencies travel.
///
/// Coupling is `1 − sqrt(propagation cost)`: the propagation cost (MacCormack
/// et al.; Lakos' CCD divided by n²) is the share of the code base an average
/// file depends on, directly or not.
///
/// Depth is `min(1, 2·log2(n + 1) / longest chain)`: a chain up to twice the
/// height of a balanced tree is free, longer ones cost in proportion. The
/// chain is counted in steps, a cycle group being one step.
fn layering(
    graph: &Graph,
    all: &[Vec<u32>],
    connected: usize,
    counts: &mut Counts,
    offenders: &mut Offenders,
) -> (Option<f64>, Option<f64>) {
    let sccs = components(all);
    let dag = condensation(all, &sccs);

    let lengths = chain_lengths(&dag);
    let deepest = (0..dag.len()).max_by_key(|&c| (lengths[c], std::cmp::Reverse(c)));
    if let Some(mut c) = deepest {
        counts.max_depth = u64::from(lengths[c]);
        loop {
            offenders.deepest_chain.push(graph.paths[sccs.members[c][0] as usize].clone());
            match dag[c].iter().copied().max_by_key(|&d| (lengths[d as usize], std::cmp::Reverse(d))) {
                Some(next) => c = next as usize,
                None => break,
            }
        }
    }

    let reach = transitive_dependencies(all, &sccs, &dag);
    let measured: Vec<(usize, u32)> =
        reach.iter().enumerate().filter_map(|(i, r)| r.map(|r| (i, r))).collect();
    let mut worst: Vec<(usize, u32)> = measured.iter().copied().filter(|&(_, r)| r > 0).collect();
    worst.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    offenders.transitive_dependencies = worst
        .iter()
        .take(OFFENDERS)
        .map(|&(i, r)| FileCount { file: graph.paths[i].clone(), count: u64::from(r) })
        .collect();

    if connected < 2 {
        return (None, None);
    }
    // Orphans depend on nothing, so the sum over all files is the sum over
    // the connected ones; a sample (huge trees only) is scaled up to it.
    let sum: u64 = measured.iter().map(|&(_, r)| u64::from(r)).sum();
    let sampled = measured.len() as f64;
    let mean = sum as f64 / sampled * graph.len() as f64 / connected as f64;
    let propagation = mean / (connected - 1) as f64;
    counts.propagation_cost = round6(propagation);
    counts.ccd = (mean * connected as f64).round() as u64 + connected as u64;
    counts.acd = round6(counts.ccd as f64 / connected as f64);
    counts.nccd = round6(counts.ccd as f64 / balanced_tree_ccd(connected as u64) as f64);

    let coupling = 1.0 - propagation.min(1.0).sqrt();
    let free_depth = 2.0 * log2_interpolated(connected as u64 + 1);
    let depth = (free_depth / counts.max_depth as f64).min(1.0);
    (Some(coupling), Some(depth))
}

/// The CCD of a complete binary tree of `n` files where each depends on its
/// children: the sum of all subtree sizes. Lakos' yardstick for NCCD.
fn balanced_tree_ccd(n: u64) -> u64 {
    let mut size = vec![1u64; n as usize + 1];
    let mut sum = 0;
    for i in (1..=n as usize).rev() {
        sum += size[i];
        if i > 1 {
            size[i / 2] += size[i];
        }
    }
    sum.max(1)
}

/// `1 − (imports beyond the per-file budget) / (all imports)`.
///
/// A file that imports more than `FAN_OUT_BUDGET` others knows too much; the
/// score is the share of imports that stay within the budget.
fn fan_out_metric(
    graph: &Graph,
    fan_out: &[u32],
    fan_in: &[u32],
    counts: &mut Counts,
    offenders: &mut Offenders,
) -> Option<f64> {
    let top = |degree: &[u32]| {
        let mut order: Vec<usize> = (0..degree.len()).filter(|&i| degree[i] > 0).collect();
        order.sort_by(|&a, &b| degree[b].cmp(&degree[a]).then(a.cmp(&b)));
        order
            .into_iter()
            .take(OFFENDERS)
            .map(|i| FileCount { file: graph.paths[i].clone(), count: u64::from(degree[i]) })
            .collect::<Vec<_>>()
    };
    offenders.fan_out = top(fan_out);
    offenders.fan_in = top(fan_in);
    counts.god_files = fan_out.iter().filter(|&&d| d > FAN_OUT_BUDGET).count() as u64;

    let excess: u64 = fan_out.iter().map(|&d| u64::from(d.saturating_sub(FAN_OUT_BUDGET))).sum();
    (!graph.edges.is_empty()).then(|| 1.0 - excess as f64 / graph.edges.len() as f64)
}

/// Newman's modularity Q (the directed form of Leicht and Newman) of the
/// best cut of the directory tree, divided by the highest Q one module per
/// directory could reach.
///
/// It answers: do imports stay inside modules more than chance would have
/// it? A module is a directory, alone or together with everything below it:
/// a feature folder split into `components/` and `hooks/` is one module, not
/// three. Of all the ways to cut the tree into such modules the one with the
/// highest Q counts. Joining folders only pays when the imports between them
/// outweigh what chance predicts for the joined module, so one folder around
/// the whole code base scores 0, and the fixed denominator keeps a cut into
/// few large modules from looking better than it is.
fn modularity(graph: &Graph, counts: &mut Counts) -> Option<f64> {
    let (directory_of, directories) = directories(graph);
    counts.directories = directories.len() as u64;
    let m = graph.edges.len() as f64;
    let mut out = vec![0u64; directories.len()];
    let mut into = vec![0u64; directories.len()];
    for &(from, to, _) in &graph.edges {
        out[directory_of[from as usize]] += 1;
        into[directory_of[to as usize]] += 1;
    }
    if out.iter().zip(&into).filter(|(o, i)| **o + **i > 0).count() < 2 {
        return None;
    }
    let expected: f64 = out.iter().zip(&into).map(|(&o, &i)| (o as f64 / m) * (i as f64 / m)).sum();
    let q = best_cut(graph, &directory_of, &directories) as f64 / (m * m);
    counts.modularity_q = round6(q);
    let best = 1.0 - expected;
    Some(if best > 0.0 { (q / best).clamp(0.0, 1.0) } else { 0.0 })
}

/// The highest modularity any cut of the directory tree reaches, times m².
///
/// A cut makes every directory either one module together with everything
/// below it, or a module of its own files next to the modules its
/// subdirectories are cut into. A module with `inside` imports between its
/// files, `out` imports leaving its files and `in` entering them (inside ones
/// count in both) adds `inside/m − out·in/m²` to Q, so the best cut of a
/// directory is the better of the two choices and is found bottom-up. The
/// arithmetic is in integers (Q times m²), so every platform agrees.
fn best_cut(graph: &Graph, directory_of: &[usize], directories: &[String]) -> i128 {
    // The tree: the directories that hold files and all their ancestors.
    // Sorted, so a directory comes before what is below it; the root is the
    // last node, whatever the names sort like.
    let mut index: BTreeMap<&str, usize> = BTreeMap::new();
    for directory in directories {
        let mut path = directory.as_str();
        while path != "." && index.insert(path, 0).is_none() {
            match path.rfind('/') {
                Some(slash) => path = &path[..slash],
                None => break,
            }
        }
    }
    for (i, slot) in index.values_mut().enumerate() {
        *slot = i;
    }
    let root = index.len();
    let names: Vec<&str> = index.keys().copied().collect();
    let node = |directory: &str| if directory == "." { root } else { index[directory] };
    let node_of: Vec<usize> = directories.iter().map(|d| node(d)).collect();
    let parent = |child: usize| names[child].rfind('/').map_or(root, |slash| index[&names[child][..slash]]);

    // Per node: imports inside, leaving and entering its own files, and
    // (`joined`) the imports whose two ends first meet at this node.
    let count = root + 1;
    let (mut inside, mut out, mut into) = (vec![0i128; count], vec![0i128; count], vec![0i128; count]);
    let mut joined = vec![0i128; count];
    for &(from, to, _) in &graph.edges {
        let (a, b) = (node_of[directory_of[from as usize]], node_of[directory_of[to as usize]]);
        out[a] += 1;
        into[b] += 1;
        if a == b {
            inside[a] += 1;
        }
        let meet = if a == root || b == root { "." } else { common_directory(names[a], names[b]) };
        joined[node(meet)] += 1;
    }

    let m = graph.edges.len() as i128;
    let value = |inside: i128, out: i128, into: i128| inside * m - out * into;
    // Totals of the subtree of each node, and the best cut of what is below.
    let (mut tree_inside, mut tree_out, mut tree_into) = (joined, out.clone(), into.clone());
    let mut below = vec![0i128; count];
    for child in (0..root).rev() {
        let whole = value(tree_inside[child], tree_out[child], tree_into[child]);
        let split = value(inside[child], out[child], into[child]) + below[child];
        let up = parent(child);
        tree_inside[up] += tree_inside[child];
        tree_out[up] += tree_out[child];
        tree_into[up] += tree_into[child];
        below[up] += whole.max(split);
    }
    // One module around everything has Q = 0, so the result is never negative.
    let whole = value(tree_inside[root], tree_out[root], tree_into[root]);
    whole.max(value(inside[root], out[root], into[root]) + below[root])
}

/// The deepest directory that contains both, `"."` when only the root does.
fn common_directory<'a>(a: &'a str, b: &str) -> &'a str {
    let mut end = 0;
    let mut segments = b.split('/');
    for segment in a.split('/') {
        if segments.next() != Some(segment) {
            break;
        }
        end += segment.len() + usize::from(end > 0);
    }
    if end == 0 { "." } else { &a[..end] }
}

/// Each file's directory as an index, and the directory names in order.
fn directories(graph: &Graph) -> (Vec<usize>, Vec<String>) {
    let mut index: BTreeMap<&str, usize> = BTreeMap::new();
    for file in 0..graph.len() {
        index.entry(graph.directory(file)).or_insert(0);
    }
    for (i, slot) in index.values_mut().enumerate() {
        *slot = i;
    }
    let of = (0..graph.len()).map(|file| index[graph.directory(file)]).collect();
    (of, index.keys().map(|d| (*d).to_string()).collect())
}

/// Robert C. Martin's package metrics with a directory as the package.
///
/// Instability `I = Ce / (Ca + Ce)`, where `Ce` counts the directory's files
/// that import outside it and `Ca` the outside files that import into it.
/// Abstractness `A` is the share of its exported declarations that are
/// interfaces, type aliases or abstract classes. `D = |A + I − 1|` is the
/// distance from the main sequence; the score is `1 −` the mean `D`,
/// weighted by the directories' file counts.
fn main_sequence(graph: &Graph, counts: &mut Counts, offenders: &mut Offenders) -> Option<f64> {
    let (directory_of, directories) = directories(graph);
    let count = directories.len();
    let mut files = vec![0u64; count];
    let mut exports = vec![(0u64, 0u64); count];
    for (&d, &(exported, abstract_exported)) in directory_of.iter().zip(&graph.exports) {
        files[d] += 1;
        exports[d].0 += u64::from(exported);
        exports[d].1 += u64::from(abstract_exported);
    }
    let mut depends_out = vec![false; graph.len()];
    let mut afferent: Vec<Vec<u32>> = vec![Vec::new(); count];
    for &(from, to, _) in &graph.edges {
        let (a, b) = (directory_of[from as usize], directory_of[to as usize]);
        if a != b {
            depends_out[from as usize] = true;
            afferent[b].push(from);
        }
    }
    let mut efferent = vec![0u64; count];
    for (&directory, &depends) in directory_of.iter().zip(&depends_out) {
        efferent[directory] += u64::from(depends);
    }

    let mut packages: Vec<Package> = Vec::new();
    let mut weighted = 0.0;
    let mut weight = 0u64;
    for d in 0..count {
        afferent[d].sort_unstable();
        afferent[d].dedup();
        let (ca, ce) = (afferent[d].len() as u64, efferent[d]);
        if ca + ce == 0 {
            continue;
        }
        let instability = ce as f64 / (ca + ce) as f64;
        let abstractness =
            if exports[d].0 == 0 { 0.0 } else { exports[d].1 as f64 / exports[d].0 as f64 };
        let distance = (abstractness + instability - 1.0).abs();
        weighted += distance * files[d] as f64;
        weight += files[d];
        packages.push(Package {
            directory: directories[d].clone(),
            files: files[d],
            instability: round6(instability),
            abstractness: round6(abstractness),
            distance: round6(distance),
        });
    }
    if packages.len() < 2 {
        return None;
    }
    let mean = weighted / weight as f64;
    counts.mean_distance = round6(mean);
    // Worst first by how much each directory pulls the mean down.
    packages.sort_by(|a, b| {
        (b.distance * b.files as f64)
            .total_cmp(&(a.distance * a.files as f64))
            .then_with(|| a.directory.cmp(&b.directory))
    });
    packages.truncate(OFFENDERS);
    offenders.main_sequence = packages;
    Some(1.0 - mean)
}
