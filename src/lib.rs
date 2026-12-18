//! ascore: one number for the architecture quality of a code base, computed
//! from its import graph.
//!
//! The pipeline: `scan` walks the tree and has each file read by its
//! language (`lang`), `resolve` turns imports into the edges of a `graph`,
//! `metrics` scores the graph together with the findings of `boundaries`
//! (package and layer rules) and `dead_code` (unreachable files, unused
//! exports) and fills the `report`; `compare` holds a head against its base. Only `lang` knows any
//! programming language.

pub mod boundaries;
pub mod compare;
pub mod config;
pub mod dead_code;
pub mod findings;
pub mod graph;
pub mod lang;
pub mod metrics;
pub mod patterns;
pub mod report;
pub mod resolve;
pub mod scan;

use std::collections::BTreeMap;
use std::path::Path;
use std::time::{Duration, Instant};

pub use config::Options;
pub use report::Report;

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
    analyze_with(root, options, &config::FileConfig::load(root)?)
}

/// Like `analyze`, but the rules (`entries`, `packages`, `layers`) come from
/// the `ascore.toml` of `rules_root` instead of the scanned directory's own.
/// Everything else in the scanned directory's `ascore.toml` still applies.
/// A comparison uses it to measure the base by the head's rules.
pub fn analyze_by_rules_of(
    root: &Path,
    rules_root: &Path,
    options: &Options,
) -> Result<(Report, Timing), String> {
    analyze_with(root, options, &config_by_rules_of(root, rules_root)?)
}

fn config_by_rules_of(root: &Path, rules_root: &Path) -> Result<config::FileConfig, String> {
    let mut file = config::FileConfig::load(root)?;
    let rules = config::FileConfig::load(rules_root)?;
    file.entries = rules.entries;
    file.packages = rules.packages;
    file.layers = rules.layers;
    Ok(file)
}

/// Scans the directory and lists what lowers its score, the findings of the
/// given kinds or of all when none is given.
pub fn find(root: &Path, options: &Options, kinds: &[findings::Kind]) -> Result<findings::FindingsReport, String> {
    let measured = measure(root, options, &config::FileConfig::load(root)?)?;
    Ok(findings::find(&measured.scan(None), kinds))
}

/// Scans the directory and returns its import graph: the scanned files and
/// the edges between them.
pub fn import_graph(root: &Path, options: &Options) -> Result<graph::Graph, String> {
    measure(root, options, &config::FileConfig::load(root)?).map(|measured| measured.graph)
}

/// Both sides of a comparison and the findings that only the head has.
pub struct Added {
    pub base: (Report, Timing),
    pub head: (Report, Timing),
    pub findings: findings::FindingsReport,
}

/// Scans a base and a head, the base by the head's rules, and lists what the
/// head added.
pub fn find_added(base: &Path, head: &Path, options: &Options) -> Result<Added, String> {
    let base = measure(base, options, &config_by_rules_of(base, head)?)?;
    let head = measure(head, options, &config::FileConfig::load(head)?)?;
    let before = findings::Before::new(&base.graph, &base.facts);
    let findings = findings::find(&head.scan(Some(before)), &[]);
    Ok(Added { base: (base.report, base.timing), head: (head.report, head.timing), findings })
}

fn analyze_with(
    root: &Path,
    options: &Options,
    file: &config::FileConfig,
) -> Result<(Report, Timing), String> {
    measure(root, options, file).map(|measured| (measured.report, measured.timing))
}

/// A scored tree with everything the score was made from.
struct Measured {
    tree: scan::Tree,
    files: Vec<lang::SourceFile>,
    graph: graph::Graph,
    imports: resolve::ImportCounts,
    facts: report::Findings,
    report: Report,
    timing: Timing,
}

impl Measured {
    fn scan<'a>(&'a self, before: Option<findings::Before<'a>>) -> findings::Scan<'a> {
        findings::Scan {
            graph: &self.graph,
            imports: self.imports,
            facts: &self.facts,
            report: &self.report,
            files: &self.files,
            written: resolve::written_imports(&self.tree, &self.files),
            before,
        }
    }
}

fn measure(root: &Path, options: &Options, file: &config::FileConfig) -> Result<Measured, String> {
    let options = options.clone().merged_with(file);
    // Bad patterns are reported before any file is read.
    let rules = boundaries::Rules::new(&options.packages, &options.layers)?;
    let entries = (!options.entries.is_empty())
        .then(|| patterns::Patterns::new(&options.entries, "entries"))
        .transpose()?;
    let mut timing = Timing::default();

    let start = Instant::now();
    let tree = scan::walk_tree(root, &options)?;
    timing.walk = start.elapsed();

    // Test files are read only to see which exports they use, which matters
    // only when dead code is measured.
    let start = Instant::now();
    let files = scan::parse_all(&tree);
    let tests = entries.is_some().then(|| scan::parse_tests(&tree));
    timing.parse = start.elapsed();

    let start = Instant::now();
    let (graph, imports, usage) = resolve::build_graph(&tree, &files, tests.as_deref());
    timing.resolve = start.elapsed();

    let start = Instant::now();
    let mut languages = BTreeMap::new();
    let mut files_without_abstractness = 0;
    for language in graph.paths.iter().filter_map(|path| lang::language_of(Path::new(path))) {
        *languages.entry(language.name().to_string()).or_default() += 1;
        files_without_abstractness += u64::from(!language.has_abstractness());
    }
    let facts = report::Findings {
        languages,
        files_without_abstractness,
        merged_files: files[..graph.len()].iter().map(|file| u64::from(file.merged_files)).sum(),
        boundaries: (!rules.is_empty()).then(|| boundaries::violations(&graph, &rules)),
        dead_code: entries.as_ref().map(|entries| dead_code::analyze(&graph, &files[..graph.len()], &usage, entries)),
    };
    let report = metrics::score_with(&graph, imports, &facts);
    timing.score = start.elapsed();

    Ok(Measured { tree, files, graph, imports, facts, report, timing })
}
