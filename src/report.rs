//! The report of a scan, and the findings it is made from.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// How many entries each of the boundary and dead-code lists keeps.
pub const FINDINGS: usize = 50;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Report {
    /// Version of the tool that produced the report.
    pub ascore: String,
    /// Version of the scoring formula.
    pub score_version: u32,
    /// The one number, 0–10000, higher is better; `null` when fewer than half
    /// of the files take part in an import between files.
    pub score: Option<u32>,
    pub metrics: Metrics,
    pub counts: Counts,
    pub offenders: Offenders,
    /// Never written to the JSON, so `None` in a report read from a file.
    #[serde(skip)]
    pub complete: Option<CompleteLists>,
}

/// The findings that `offenders` cuts for display, in full. `compare` needs
/// them to name what is new.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CompleteLists {
    pub files_in_cycles: Vec<String>,
    pub files_in_potential_cycles: Vec<String>,
    pub boundary_violations: Vec<BoundaryViolation>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Metrics {
    pub acyclicity: Metric,
    pub modularity: Metric,
    pub coupling: Metric,
    pub fan_out: Metric,
    pub depth: Metric,
    pub main_sequence: Metric,
    #[serde(default)]
    pub boundaries: Metric,
    #[serde(default)]
    pub dead_code: Metric,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Metric {
    /// 0–1, or `null` when the tree gives the metric nothing to measure
    /// (its weight is then shared among the others).
    pub score: Option<f64>,
    pub weight: f64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Counts {
    pub files: u64,
    /// The source files read: more than `files` when a node stands for several
    /// files (a Go package).
    #[serde(default)]
    pub source_files: u64,
    /// Files with at least one import to or from another scanned file.
    pub connected_files: u64,
    /// Files with no import to or from another scanned file.
    pub orphans: u64,
    pub directories: u64,
    pub edges: u64,
    /// Edges written as `import type` or otherwise explicit, and unmarked
    /// ones the compiler erases.
    pub type_only_edges: u64,
    /// Edges the compiler erases because the file uses the name only as a
    /// type, though the import is not written as `import type`.
    pub unmarked_type_only_edges: u64,
    pub external_imports: u64,
    pub unresolved_relative_imports: u64,
    /// Independent dependency cycles: for every cycle group, its edges minus
    /// its files plus one, the edges to Python's parent packages included. At most this many imports must go to make the
    /// graph acyclic, and it is the count `compare` guards.
    pub cycles: u64,
    /// Groups of files that all import each other, directly or not.
    pub cycle_groups: u64,
    pub files_in_cycles: u64,
    /// Files in cycles when lazy and unmarked type-only edges count as well.
    pub files_in_potential_cycles: u64,
    /// Steps on the longest dependency chain; a cycle group is one step.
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
    /// Newman's modularity Q of the best cut of the directory tree, before
    /// normalising.
    pub modularity_q: f64,
    /// Mean distance from Martin's main sequence over directories, 0–1.
    pub mean_distance: f64,
    /// Imports that break a package or layer rule (0 without rules).
    #[serde(default)]
    pub boundary_violations: u64,
    /// Exported names of files that are not entries that no import uses.
    #[serde(default)]
    pub unused_exports: u64,
    /// Files no entry reaches.
    #[serde(default)]
    pub unreachable_files: u64,
    /// Exported names of the files that are not entries.
    #[serde(default)]
    pub exported_names: u64,
    #[serde(default)]
    pub entries: u64,
    /// Scanned files per language, by the language's name.
    #[serde(default)]
    pub languages: BTreeMap<String, u64>,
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
    /// At most `FINDINGS`, sorted by importer, then imported file.
    #[serde(default)]
    pub boundary_violations: Vec<BoundaryViolation>,
    /// At most `FINDINGS`, sorted by file, then name.
    #[serde(default)]
    pub unused_exports: Vec<UnusedExport>,
    /// At most `FINDINGS`, sorted.
    #[serde(default)]
    pub unreachable_files: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub struct BoundaryViolation {
    pub from: String,
    pub to: String,
    pub rule: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UnusedExport {
    pub file: String,
    pub name: String,
}

/// What is known of the files besides the graph, to be scored together with it.
#[derive(Debug, Clone, Default)]
pub struct Findings {
    /// Files of the graph per language, by the language's name.
    pub languages: BTreeMap<String, u64>,
    /// Files of the graph whose language has no abstractness to measure
    /// (see `Language::has_abstractness`).
    pub files_without_abstractness: u64,
    /// The files the nodes of the graph stand for besides one each.
    pub merged_files: u64,
    /// Every violation, or `None` when no package or layer rule is configured.
    pub boundaries: Option<Vec<BoundaryViolation>>,
    pub dead_code: Option<DeadCode>,
}

#[derive(Debug, Clone, Default)]
pub struct DeadCode {
    pub entries: u64,
    /// Exported names of the files that are not entries.
    pub exported_names: u64,
    /// Sorted by file, then name.
    pub unused_exports: Vec<UnusedExport>,
    /// Sorted.
    pub unreachable_files: Vec<String>,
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
