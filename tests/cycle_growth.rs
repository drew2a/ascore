//! A cycle that grows along a long chain without a new cycle appearing:
//! `compare` guards the number of files in cycles on its own.

mod common;

use std::path::Path;

use ascore::compare::{compare, Rule};
use ascore::graph::Graph;
use ascore::metrics::score;
use ascore::resolve::ImportCounts;
use common::{code, run, scan, stdout, write_tree};

const RULE: Rule = Rule { margin: 25, allow_new_cycles: false, allow_new_violations: false };
const ALLOW: Rule = Rule { margin: 25, allow_new_cycles: true, allow_new_violations: false };

fn report(files: usize, edges: &[(u32, u32)]) -> ascore::Report {
    let paths: Vec<String> = (0..files).map(|i| format!("f{i:02}.ts")).collect();
    let edges = edges.iter().map(|&(a, b)| (a, b, false)).collect();
    score(&Graph::new(paths, edges, vec![(0, 0); files]), ImportCounts::default())
}

// Library level. Base: ring 0->1->2->0 (3 files, 1 cycle) plus 3->4->5 outside.
fn ring3() -> ascore::Report {
    report(6, &[(0, 1), (1, 2), (2, 0), (3, 4), (4, 5)])
}

#[test]
fn more_files_in_cycles_with_the_same_number_of_cycles_fails() {
    // Head: the ring 0->1->2->3->0 with 4 files: still 4 - 4 + 1 = 1 cycle.
    let head = report(6, &[(0, 1), (1, 2), (2, 3), (3, 0), (4, 5)]);
    let base = ring3();
    assert_eq!(base.counts.cycles, 1);
    assert_eq!(head.counts.cycles, 1);
    assert_eq!(base.counts.files_in_cycles, 3);
    assert_eq!(head.counts.files_in_cycles, 4);
    let verdict = compare(&base, &head, Rule { margin: 10_000, allow_new_cycles: false, allow_new_violations: false });
    assert!(!verdict.passed());
    assert!(verdict.failures.iter().any(|f| f.contains("files in")), "{:?}", verdict.failures);
    let allowed = compare(&base, &head, Rule { margin: 10_000, allow_new_cycles: true, allow_new_violations: false });
    assert!(allowed.passed());
}

#[test]
fn fewer_or_equal_files_in_cycles_passes() {
    let big = report(6, &[(0, 1), (1, 2), (2, 3), (3, 0), (4, 5)]);
    let small = ring3();
    let wide = Rule { margin: 10_000, allow_new_cycles: false, allow_new_violations: false };
    assert!(compare(&big, &small, wide).passed());
    assert!(compare(&small, &small, wide).passed());
}

// End to end.

/// A 60-file chain `chain/c00 -> c01 -> ... -> c59` with one back import
/// `c<from> -> c00`, beside 300 acyclic files in 15 feature folders.
fn write_app(root: &Path, back_import_from: usize) {
    let mut files: Vec<(String, String)> = Vec::new();
    for i in 0..60 {
        let mut text = String::from("export const v = 1;\n");
        if i < 59 {
            text.push_str(&format!("import './c{:02}.js';\n", i + 1));
        }
        if i == back_import_from {
            text.push_str("import './c00.js';\n");
        }
        files.push((format!("src/chain/c{i:02}.ts"), text));
    }
    let mut seed: u64 = 7;
    let mut next = |n: usize| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((seed >> 33) % n as u64) as usize
    };
    for d in 0..15 {
        for f in 0..20 {
            let mut text = String::from("export const v = 1;\n");
            let mut seen = Vec::new();
            for _ in 0..4 {
                // Only imports into the folder below keep the feature folders
                // shallow (15 steps at most), so the chain is the longest path.
                if d == 0 {
                    continue;
                }
                let (td, tf) = (d - 1, next(20));
                if seen.contains(&(td, tf)) {
                    continue;
                }
                seen.push((td, tf));
                text.push_str(&format!("import '../g{td:02}/f{tf:02}.js';\n"));
            }
            files.push((format!("src/g{d:02}/f{f:02}.ts"), text));
        }
    }
    let refs: Vec<(&str, &str)> = files.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    write_tree(root, &refs);
}

/// base: back import from c19 (cycle of 20 files); head: from c39 (40 files).
fn base_and_head() -> (tempfile::TempDir, tempfile::TempDir) {
    let base = tempfile::tempdir().unwrap();
    let head = tempfile::tempdir().unwrap();
    write_app(base.path(), 19);
    write_app(head.path(), 39);
    (base, head)
}

#[test]
fn a_cycle_that_grows_along_a_chain_is_caught_even_if_the_score_rises() {
    let (b, h) = base_and_head();
    let (base, head) = (scan(b.path()), scan(h.path()));
    println!(
        "GROWTH base: score {} files_in_cycles {} max_depth {}; head: score {} files_in_cycles {} max_depth {}",
        base.score, base.counts.files_in_cycles, base.counts.max_depth,
        head.score, head.counts.files_in_cycles, head.counts.max_depth
    );
    assert_eq!(base.counts.cycles, 1);
    assert_eq!(head.counts.cycles, 1);
    assert_eq!(base.counts.files_in_cycles, 20);
    assert_eq!(head.counts.files_in_cycles, 40);
    assert!(head.counts.max_depth < base.counts.max_depth);
    // The reason for the rule: the shorter chain pays for the bigger tangle.
    assert!(head.score > base.score, "{} vs {}", head.score, base.score);

    let verdict = compare(&base, &head, RULE);
    assert!(!verdict.passed());
    assert!(verdict.failures.iter().any(|f| f.contains("files in")), "{:?}", verdict.failures);
    assert!(!verdict.failures.iter().any(|f| f.contains("score dropped")));
    assert!(compare(&base, &head, ALLOW).passed());
}

#[test]
fn cli_reports_files_in_cycles_and_fails_on_growth() {
    let (b, h) = base_and_head();
    let (bp, hp) = (b.path().to_str().unwrap(), h.path().to_str().unwrap());
    let out = run(&["compare", bp, hp]);
    assert_eq!(code(&out), 1, "{}", stdout(&out));
    let text = stdout(&out);
    assert!(text.contains("files in cycles: 20 → 40"), "{text}");
    assert!(text.contains("cycles: 1 → 1"));

    let out = run(&["compare", bp, hp, "--allow-new-cycles"]);
    assert_eq!(code(&out), 0, "{}", stdout(&out));
    assert!(stdout(&out).contains("files in cycles: 20 → 40"));
}

#[test]
fn cli_head_toml_can_allow_it() {
    let (b, h) = base_and_head();
    std::fs::write(h.path().join("ascore.toml"), "[compare]\nallow_new_cycles = true\n").unwrap();
    let out = run(&["compare", b.path().to_str().unwrap(), h.path().to_str().unwrap()]);
    assert_eq!(code(&out), 0, "{}", stdout(&out));
}
