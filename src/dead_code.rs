//! Dead code between files: files no entry reaches, and exported names
//! nothing imports.

use std::collections::BTreeSet;

use crate::graph::Graph;
use crate::lang::SourceFile;
use crate::metrics::{Counts, Findings, Offenders, UnusedExport, FINDINGS};
use crate::patterns::Patterns;
use crate::resolve::Usage;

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

/// The entries are the files matching one of the `entries` patterns of
/// `ascore.toml`. A file is reachable when an entry reaches it along the
/// edges of the graph, or when it runs because a reachable file does; an export is unused when no import names it, in a
/// file that no import takes as a whole. Entries are the roots of the graph,
/// so their exports are not judged.
pub fn analyze(
    graph: &Graph,
    files: &[SourceFile],
    usage: &Usage,
    entries: &Patterns,
) -> DeadCode {
    let n = graph.len();
    let is_entry: Vec<bool> = graph.paths.iter().map(|path| entries.matches(path)).collect();

    let successors = graph.loaded(crate::graph::EdgeKind::Marked);
    let mut reached = is_entry.clone();
    let mut stack: Vec<u32> = (0..n as u32).filter(|&f| is_entry[f as usize]).collect();
    while let Some(file) = stack.pop() {
        for &next in successors[file as usize].iter().chain(&graph.enclosing[file as usize]) {
            if !reached[next as usize] {
                reached[next as usize] = true;
                stack.push(next);
            }
        }
    }

    let mut dead = DeadCode {
        entries: is_entry.iter().filter(|&&e| e).count() as u64,
        ..DeadCode::default()
    };
    let no_names = BTreeSet::new();
    for (i, file) in files.iter().enumerate() {
        if !reached[i] {
            dead.unreachable_files.push(file.path.clone());
        }
        if is_entry[i] {
            continue;
        }
        dead.exported_names += file.export_names.len() as u64;
        if usage.whole.get(i).copied().unwrap_or(false) {
            continue;
        }
        let used = usage.names.get(i).unwrap_or(&no_names);
        for name in file.export_names.iter().filter(|name| !used.contains(*name)) {
            dead.unused_exports.push(UnusedExport { file: file.path.clone(), name: name.clone() });
        }
    }
    dead
}

/// `1 − (unused exports + unreachable files) / (exported names of non-entry
/// files + files)`; not measured when that is 0.
pub fn metric(
    graph: &Graph,
    findings: &Findings,
    counts: &mut Counts,
    offenders: &mut Offenders,
) -> Option<f64> {
    let dead = findings.dead_code.as_ref()?;
    counts.entries = dead.entries;
    counts.exported_names = dead.exported_names;
    counts.unused_exports = dead.unused_exports.len() as u64;
    counts.unreachable_files = dead.unreachable_files.len() as u64;
    offenders.unused_exports = dead.unused_exports.iter().take(FINDINGS).cloned().collect();
    offenders.unreachable_files = dead.unreachable_files.iter().take(FINDINGS).cloned().collect();
    let whole = dead.exported_names + graph.len() as u64;
    (whole > 0).then(|| 1.0 - (counts.unused_exports + counts.unreachable_files) as f64 / whole as f64)
}
