//! ascore: one number for the architecture quality of a code base, computed
//! from its import graph.
//!
//! The pipeline: `scan` walks the tree and has each file read by its
//! language (`lang`), `resolve` turns imports into the edges of a `graph`,
//! `metrics` scores the graph. Only `lang` knows any programming language.

pub mod compare;
pub mod config;
pub mod graph;
pub mod lang;
pub mod metrics;
pub mod resolve;
pub mod scan;

use std::path::Path;
use std::time::{Duration, Instant};

pub use config::Options;
pub use metrics::Report;

/// How long each phase of a scan took. Never part of the report: the report
/// must be the same on every run.
#[derive(Debug, Clone, Copy, Default)]
pub struct Timing {
    pub walk: Duration,
    pub parse: Duration,
    pub resolve: Duration,
    pub score: Duration,
}

/// Scans the directory and scores it. `ascore.toml` at its root, if any, is
/// applied under the given options.
pub fn analyze(root: &Path, options: &Options) -> Result<Report, String> {
    analyze_timed(root, options).map(|(report, _)| report)
}

pub fn analyze_timed(root: &Path, options: &Options) -> Result<(Report, Timing), String> {
    let options = options.clone().merged_with(&config::FileConfig::load(root)?);
    let mut timing = Timing::default();

    let start = Instant::now();
    let tree = scan::walk_tree(root, &options)?;
    timing.walk = start.elapsed();

    let start = Instant::now();
    let files = scan::parse_all(&tree);
    timing.parse = start.elapsed();

    let start = Instant::now();
    let (graph, imports) = resolve::build_graph(&tree, &files);
    timing.resolve = start.elapsed();

    let start = Instant::now();
    let report = metrics::score(&graph, imports);
    timing.score = start.elapsed();

    Ok((report, timing))
}
