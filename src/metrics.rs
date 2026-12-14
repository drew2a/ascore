//! The sub-metrics and the one number they add up to.
//!
//! Every sub-metric is a value between 0 (worst) and 1 (best) that moves
//! smoothly when a file or an import is added, so a small change to the code
//! is a small change to the score. The formulas and the reasons for them are
//! in the README.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::graph::{
    chain_lengths, components, condensation, log2_interpolated, transitive_dependencies, Graph,
};
use crate::resolve::ImportCounts;

/// Bump when the formula changes: scores of different versions do not compare.
pub const SCORE_VERSION: u32 = 1;

pub const WEIGHT_ACYCLICITY: f64 = 0.25;
pub const WEIGHT_MODULARITY: f64 = 0.20;
pub const WEIGHT_COUPLING: f64 = 0.20;
pub const WEIGHT_FAN_OUT: f64 = 0.15;
pub const WEIGHT_DEPTH: f64 = 0.10;
pub const WEIGHT_MAIN_SEQUENCE: f64 = 0.10;

/// Imports of other files a single file may have before the rest counts
/// against the score.
pub const FAN_OUT_BUDGET: u32 = 15;

/// How many entries each "worst offenders" list keeps.
const OFFENDERS: usize = 10;
/// How many files of one cycle group are listed.
const CYCLE_FILES: usize = 50;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Report {
    /// Version of the tool that produced the report.
    pub ascore: String,
    /// Version of the scoring formula.
    pub score_version: u32,
    /// The one number, 0–10000, higher is better.
    pub score: u32,
    pub metrics: Metrics,
    pub counts: Counts,
    pub offenders: Offenders,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Metrics {
    pub acyclicity: Metric,
    pub modularity: Metric,
    pub coupling: Metric,
    pub fan_out: Metric,
    pub depth: Metric,
    pub main_sequence: Metric,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Metric {
    /// 0–1, or `null` when the tree gives the metric nothing to measure
    /// (its weight is then shared among the others).
    pub score: Option<f64>,
    pub weight: f64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Counts {
    pub files: u64,
    /// Files with at least one import to or from another scanned file.
    pub connected_files: u64,
    /// Files with no import to or from another scanned file.
    pub orphans: u64,
    pub directories: u64,
    pub edges: u64,
    pub type_only_edges: u64,
    pub external_imports: u64,
    pub unresolved_relative_imports: u64,
    /// Independent dependency cycles: for every cycle group, its edges minus
    /// its files plus one. This is the number of imports that must go to
    /// make the graph acyclic, and the count `compare` guards.
    pub cycles: u64,
    /// Groups of files that all import each other, directly or not.
    pub cycle_groups: u64,
    pub files_in_cycles: u64,
    /// Files on the longest dependency chain.
    pub max_depth: u64,
    /// Files that import more than the fan-out budget.
    pub god_files: u64,
    /// Lakos: sum over files of the files each needs, itself included.
    pub ccd: u64,
    /// Lakos: `ccd` per file.
    pub acd: f64,
    /// Lakos: `ccd` relative to a balanced binary tree of the same size.
    pub nccd: f64,
    /// Share of the code base an average file depends on, 0–1.
    pub propagation_cost: f64,
    /// Newman's modularity Q of the directory structure, before normalising.
    pub modularity_q: f64,
    /// Mean distance from Martin's main sequence over directories, 0–1.
    pub mean_distance: f64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Offenders {
    pub cycles: Vec<CycleGroup>,
    pub fan_out: Vec<FileCount>,
    pub fan_in: Vec<FileCount>,
    pub transitive_dependencies: Vec<FileCount>,
    /// One file per step of the longest dependency chain, importer first.
    pub deepest_chain: Vec<String>,
    pub main_sequence: Vec<Package>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CycleGroup {
    pub size: u64,
    pub cycles: u64,
    pub files: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FileCount {
    pub file: String,
    pub count: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Package {
    pub directory: String,
    pub files: u64,
    pub instability: f64,
    pub abstractness: f64,
    pub distance: f64,
}

/// Scores a dependency graph.
pub fn score(graph: &Graph, imports: ImportCounts) -> Report {
    let n = graph.len();
    let all = graph.successors(false);
    let runtime = graph.successors(true);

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
        type_only_edges: graph.edges.iter().filter(|e| e.2).count() as u64,
        external_imports: imports.external,
        unresolved_relative_imports: imports.unresolved_relative,
        ..Counts::default()
    };
    let mut offenders = Offenders::default();

    let acyclicity = acyclicity(graph, &runtime, connected, &mut counts, &mut offenders);
    let (coupling, depth) = layering(graph, &all, connected, &mut counts, &mut offenders);
    let fan_out_score = fan_out_metric(graph, &fan_out, &fan_in, &mut counts, &mut offenders);
    let modularity = modularity(graph, &mut counts);
    let main_sequence = main_sequence(graph, &mut counts, &mut offenders);

    let metrics = Metrics {
        acyclicity: Metric { score: acyclicity.map(round6), weight: WEIGHT_ACYCLICITY },
        modularity: Metric { score: modularity.map(round6), weight: WEIGHT_MODULARITY },
        coupling: Metric { score: coupling.map(round6), weight: WEIGHT_COUPLING },
        fan_out: Metric { score: fan_out_score.map(round6), weight: WEIGHT_FAN_OUT },
        depth: Metric { score: depth.map(round6), weight: WEIGHT_DEPTH },
        main_sequence: Metric { score: main_sequence.map(round6), weight: WEIGHT_MAIN_SEQUENCE },
    };
    Report {
        ascore: env!("CARGO_PKG_VERSION").to_string(),
        score_version: SCORE_VERSION,
        score: total(&metrics),
        metrics,
        counts,
        offenders,
    }
}

/// The weighted mean of the sub-metrics that could be measured, as 0–10000.
/// A tree with nothing to measure (no imports between files) has no known
/// flaw and scores 10000.
pub fn total(metrics: &Metrics) -> u32 {
    let parts = [
        &metrics.acyclicity,
        &metrics.modularity,
        &metrics.coupling,
        &metrics.fan_out,
        &metrics.depth,
        &metrics.main_sequence,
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
        return 10_000;
    }
    (sum / weight * 10_000.0).round() as u32
}

/// Rounded to six decimals so the JSON is identical on every platform.
fn round6(value: f64) -> f64 {
    (value * 1e6).round() / 1e6
}

/// `1 − sqrt(files in cycles / connected files)`, over runtime imports.
///
/// The square root makes the first cycles cost the most: going from none to
/// a few is the architectural event, a tangle growing by one more file less so.
fn acyclicity(
    graph: &Graph,
    runtime: &[Vec<u32>],
    connected: usize,
    counts: &mut Counts,
    offenders: &mut Offenders,
) -> Option<f64> {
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
            files: members.iter().take(CYCLE_FILES).map(|&f| graph.paths[f as usize].clone()).collect(),
        });
    }
    groups.sort_by(|a, b| b.size.cmp(&a.size).then_with(|| a.files.cmp(&b.files)));
    groups.truncate(OFFENDERS);
    offenders.cycles = groups;

    (connected > 0).then(|| 1.0 - (counts.files_in_cycles as f64 / connected as f64).sqrt())
}

/// Coupling and depth, both from how far dependencies travel.
///
/// Coupling is `1 − sqrt(propagation cost)`: the propagation cost (MacCormack
/// et al.; Lakos' CCD divided by n²) is the share of the code base an average
/// file depends on, directly or not.
///
/// Depth is `min(1, 2·log2(n + 1) / longest chain)`: a chain up to twice the
/// height of a balanced tree is free, longer ones cost in proportion.
fn layering(
    graph: &Graph,
    all: &[Vec<u32>],
    connected: usize,
    counts: &mut Counts,
    offenders: &mut Offenders,
) -> (Option<f64>, Option<f64>) {
    let sccs = components(all);
    let dag = condensation(all, &sccs);

    let lengths = chain_lengths(&sccs, &dag);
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

/// Newman's modularity Q (the directed form of Leicht and Newman) with one
/// community per directory, divided by the highest Q that partition could
/// reach, floored at 0.
///
/// It answers: do imports stay inside folders more than chance would have it?
fn modularity(graph: &Graph, counts: &mut Counts) -> Option<f64> {
    let (directory_of, directories) = directories(graph);
    counts.directories = directories.len() as u64;
    let m = graph.edges.len() as f64;
    let mut inside = 0u64;
    let mut out = vec![0u64; directories.len()];
    let mut into = vec![0u64; directories.len()];
    for &(from, to, _) in &graph.edges {
        let (a, b) = (directory_of[from as usize], directory_of[to as usize]);
        out[a] += 1;
        into[b] += 1;
        inside += u64::from(a == b);
    }
    if out.iter().zip(&into).filter(|(o, i)| **o + **i > 0).count() < 2 {
        return None;
    }
    let expected: f64 = out.iter().zip(&into).map(|(&o, &i)| (o as f64 / m) * (i as f64 / m)).sum();
    let q = inside as f64 / m - expected;
    counts.modularity_q = round6(q);
    let best = 1.0 - expected;
    Some(if best > 0.0 { (q / best).clamp(0.0, 1.0) } else { 0.0 })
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
    for file in 0..graph.len() {
        let d = directory_of[file];
        files[d] += 1;
        exports[d].0 += u64::from(graph.exports[file].0);
        exports[d].1 += u64::from(graph.exports[file].1);
    }
    // Edges are sorted by importer, then by imported file, so "first time
    // this file is seen in this role" is a change of the neighbouring entry.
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
    for file in 0..graph.len() {
        efferent[directory_of[file]] += u64::from(depends_out[file]);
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
