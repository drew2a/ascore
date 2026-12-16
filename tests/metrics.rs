//! Exact per-metric arithmetic on in-memory graphs. Every expected value is
//! derived by hand from the formulas in docs/score.md.

mod common;

use ascore::graph::{EdgeKind, Graph};
use ascore::metrics::score;
use ascore::resolve::ImportCounts;
use common::assert_close;

fn graph(paths: &[&str], edges: &[(u32, u32, EdgeKind)]) -> Graph {
    let exports = vec![(0, 0); paths.len()];
    Graph::new(paths.iter().map(|p| p.to_string()).collect(), edges.to_vec(), exports)
}

fn report(paths: &[&str], edges: &[(u32, u32, EdgeKind)]) -> ascore::Report {
    score(&graph(paths, edges), ImportCounts::default())
}

#[test]
fn tree_without_imports_is_not_measured() {
    // Nothing is measurable: no connected files, no edges, one directory.
    let r = report(&["a.ts", "b.ts", "c.ts"], &[]);
    assert_eq!(r.score, None);
    assert_eq!(r.counts.orphans, 3);
    assert_eq!(r.counts.connected_files, 0);
    for m in [
        &r.metrics.acyclicity,
        &r.metrics.modularity,
        &r.metrics.coupling,
        &r.metrics.fan_out,
        &r.metrics.depth,
        &r.metrics.main_sequence,
    ] {
        assert!(m.score.is_none());
    }
}

#[test]
fn empty_graph_is_not_measured() {
    assert_eq!(report(&[], &[]).score, None);
}

#[test]
fn single_import_leaves_out_unmeasurable_metrics_and_reshares_weight() {
    // a -> b in one directory, c is an orphan.
    // modularity and main_sequence need two directories: not measured.
    // acyclicity 1; coupling: reach a=1, b=0, mean 1/2, propagation (1/2)/(2-1) = 0.5,
    // 1 - sqrt(0.5) = 0.292893; fan_out 1; depth: chain 2, free 2*log2(3) = 3 -> 1.
    // Weights left: 0.22 + 0.17 + 0.13 = 0.52 (depth has none).
    // (0.22 + 0.17*0.292893 + 0.13) / 0.52 = 0.768831 -> 7688.
    let r = report(&["a.ts", "b.ts", "c.ts"], &[(0, 1, EdgeKind::Value)]);
    assert!(r.metrics.modularity.score.is_none());
    assert!(r.metrics.main_sequence.score.is_none());
    assert_close(r.metrics.acyclicity.score, 1.0, "acyclicity");
    assert_close(r.metrics.coupling.score, 0.292893, "coupling");
    assert_close(r.metrics.fan_out.score, 1.0, "fan_out");
    assert_close(r.metrics.depth.score, 1.0, "depth");
    assert_eq!(r.score, Some(7688));
    // Orphans are counted but neither raise nor lower the score.
    assert_eq!(r.counts.files, 3);
    assert_eq!(r.counts.connected_files, 2);
    assert_eq!(r.counts.orphans, 1);
    assert_eq!(r.counts.edges, 1);
}

#[test]
fn two_file_cycle() {
    // x <-> y in different directories. n = 2, both in one cycle group.
    // cycles = edges - files + 1 = 2 - 2 + 1 = 1.
    // acyclicity 1 - sqrt(2/2) = 0.
    // coupling: each reaches the other, mean 1, propagation 1/(2-1) = 1 -> 0.
    // depth: the group is one step, chain 1, free 3 -> 1. fan_out 1.
    // modularity: m=2. One module per folder: inside 0, expected 0.25+0.25,
    //   Q = -0.5. One module around both: inside 2, expected 1, Q = 0 -> 0.
    // main sequence: each dir Ce=1, Ca=1, I=0.5, A=0, D=0.5 -> 0.5.
    // score = (0.13 + 0.09*0.5) / (0.22 + 0.17 + 0.17 + 0.13 + 0.09) = 0.224359 -> 2244. ccd = 1*2 + 2 = 4.
    let r = report(&["a/x.ts", "b/y.ts"], &[(0, 1, EdgeKind::Value), (1, 0, EdgeKind::Value)]);
    assert_close(r.metrics.acyclicity.score, 0.0, "acyclicity");
    assert_close(r.metrics.modularity.score, 0.0, "modularity");
    assert_close(r.metrics.coupling.score, 0.0, "coupling");
    assert_close(r.metrics.fan_out.score, 1.0, "fan_out");
    assert_close(r.metrics.depth.score, 1.0, "depth");
    assert_close(r.metrics.main_sequence.score, 0.5, "main_sequence");
    assert_eq!(r.score, Some(2244));
    assert_eq!(r.counts.cycles, 1);
    assert_eq!(r.counts.cycle_groups, 1);
    assert_eq!(r.counts.files_in_cycles, 2);
    assert_eq!(r.counts.max_depth, 1);
    assert_eq!(r.counts.ccd, 4);
    assert_close(Some(r.counts.propagation_cost), 1.0, "propagation_cost");
    assert_eq!(r.offenders.cycles[0].files, vec!["a/x.ts", "b/y.ts"]);
}

#[test]
fn three_file_ring() {
    // a -> b -> c -> a in one directory: 3 edges, 3 files, cycles = 3 - 3 + 1 = 1.
    // acyclicity 0; coupling: each reaches 2 others, propagation 2/2 = 1 -> 0.
    // depth: the ring is one step, free 2*log2(4) = 4 -> 1. fan_out 1. Two metrics not measured.
    // score = 0.13 / (0.22 + 0.17 + 0.13) = 0.25 -> 2500.
    let r = report(&["a.ts", "b.ts", "c.ts"], &[(0, 1, EdgeKind::Value), (1, 2, EdgeKind::Value), (2, 0, EdgeKind::Value)]);
    assert_eq!(r.counts.cycles, 1);
    assert_eq!(r.counts.cycle_groups, 1);
    assert_eq!(r.counts.files_in_cycles, 3);
    assert_eq!(r.counts.max_depth, 1);
    assert_close(r.metrics.acyclicity.score, 0.0, "acyclicity");
    assert_close(r.metrics.coupling.score, 0.0, "coupling");
    assert_close(r.metrics.depth.score, 1.0, "depth");
    assert_eq!(r.score, Some(2500));
}

#[test]
fn two_cycles_sharing_a_file_count_as_independent_cycles() {
    // a <-> b and a <-> c: one strongly connected group {a, b, c} with 4 edges.
    // independent cycles = 4 - 3 + 1 = 2, but only one group.
    let r = report(&["a.ts", "b.ts", "c.ts"], &[(0, 1, EdgeKind::Value), (1, 0, EdgeKind::Value), (0, 2, EdgeKind::Value), (2, 0, EdgeKind::Value)]);
    assert_eq!(r.counts.cycles, 2);
    assert_eq!(r.counts.cycle_groups, 1);
    assert_eq!(r.counts.files_in_cycles, 3);
    assert_eq!(r.offenders.cycles[0].cycles, 2);
    assert_eq!(r.offenders.cycles[0].size, 3);
}

#[test]
fn separate_groups_add_up() {
    // {a, b} and {c, d, e}: independent cycles 1 + 1, groups 2, files in cycles 5.
    let r = report(
        &["a.ts", "b.ts", "c.ts", "d.ts", "e.ts", "f.ts"],
        &[(0, 1, EdgeKind::Value), (1, 0, EdgeKind::Value), (2, 3, EdgeKind::Value), (3, 4, EdgeKind::Value), (4, 2, EdgeKind::Value), (0, 5, EdgeKind::Value)],
    );
    assert_eq!(r.counts.cycles, 2);
    assert_eq!(r.counts.cycle_groups, 2);
    assert_eq!(r.counts.files_in_cycles, 5);
    // connected = 6: acyclicity 1 - sqrt(5/6) = 0.087129.
    assert_close(r.metrics.acyclicity.score, 0.087129, "acyclicity");
    // The largest group is listed first.
    assert_eq!(r.offenders.cycles[0].size, 3);
}

#[test]
fn cycle_closed_only_by_a_type_import_is_not_a_cycle() {
    // a -> b at run time, b -> a only as `import type`.
    // No runtime cycle: cycles 0, acyclicity 1.
    // Coupling and depth use all edges: the pair reaches each other, propagation 1 -> 0;
    // chain: the pair counts as 2 files, free 3 -> 1. fan_out 1. One directory.
    // score = (0.22 + 0 + 0.13) / 0.52 = 0.673077 -> 6731.
    let r = report(&["a.ts", "b.ts"], &[(0, 1, EdgeKind::Value), (1, 0, EdgeKind::Marked)]);
    assert_eq!(r.counts.cycles, 0);
    assert_eq!(r.counts.cycle_groups, 0);
    assert_eq!(r.counts.files_in_cycles, 0);
    assert_eq!(r.counts.edges, 2);
    assert_eq!(r.counts.type_only_edges, 1);
    assert_close(r.metrics.acyclicity.score, 1.0, "acyclicity");
    assert_close(r.metrics.coupling.score, 0.0, "coupling");
    assert_eq!(r.score, Some(6731));
}

#[test]
fn duplicate_imports_merge_and_self_imports_vanish() {
    // A pair is type-only only when every import between the two files is.
    let r = report(
        &["a.ts", "b.ts", "c.ts"],
        &[(0, 1, EdgeKind::Marked), (0, 1, EdgeKind::Value), (0, 0, EdgeKind::Value), (1, 2, EdgeKind::Marked), (1, 2, EdgeKind::Marked)],
    );
    assert_eq!(r.counts.edges, 2);
    assert_eq!(r.counts.type_only_edges, 1);
}

#[test]
fn coupling_of_a_star() {
    // a imports b and c: reach a=2, b=0, c=0; mean 2/3; propagation (2/3)/2 = 1/3;
    // coupling 1 - sqrt(1/3) = 0.42265. ccd = 2 + 3 = 5; acd = 5/3.
    let r = report(&["a.ts", "b.ts", "c.ts"], &[(0, 1, EdgeKind::Value), (0, 2, EdgeKind::Value)]);
    assert_close(r.metrics.coupling.score, 0.42265, "coupling");
    assert_close(Some(r.counts.propagation_cost), 0.333333, "propagation_cost");
    assert_eq!(r.counts.ccd, 5);
    assert_close(Some(r.counts.acd), 1.666667, "acd");
}

#[test]
fn modularity_main_sequence_and_all_metrics_of_a_chain_across_two_folders() {
    // Files 0..3 = a/x, a/y, b/x, b/y; edges a/x->a/y, a/y->b/x, b/x->b/y (a chain).
    // m = 3, inside = 2. out_a = 2 (ax->ay, ay->bx), in_a = 1; out_b = 1, in_b = 2.
    // expected = (2/3)(1/3) + (1/3)(2/3) = 4/9; Q = 2/3 - 4/9 = 2/9; best = 5/9;
    // modularity = (2/9)/(5/9) = 0.4.
    // coupling: reach 3,2,1,0 -> mean 1.5; propagation 1.5/3 = 0.5 -> 0.292893.
    // depth: chain 4, free 2*log2(5) = 4.5 -> 1. fan_out 1. acyclicity 1.
    // main sequence: dir a: Ce = 1 (ay), Ca = 0 -> I = 1, A = 0, D = 0;
    //   dir b: Ce = 0, Ca = 1 -> I = 0, D = 1. Weighted mean (0*2 + 1*2)/4 = 0.5 -> 0.5.
    // score = (0.22 + 0.17*0.4 + 0.17*0.292893 + 0.13 + 0.09*0.5) / 0.78 = 0.657426 -> 6574.
    let r = report(
        &["a/x.ts", "a/y.ts", "b/x.ts", "b/y.ts"],
        &[(0, 1, EdgeKind::Value), (1, 2, EdgeKind::Value), (2, 3, EdgeKind::Value)],
    );
    assert_close(r.metrics.modularity.score, 0.4, "modularity");
    assert_close(Some(r.counts.modularity_q), 0.222222, "modularity_q");
    assert_close(r.metrics.coupling.score, 0.292893, "coupling");
    assert_close(r.metrics.depth.score, 1.0, "depth");
    assert_close(r.metrics.main_sequence.score, 0.5, "main_sequence");
    assert_close(Some(r.counts.mean_distance), 0.5, "mean_distance");
    assert_eq!(r.score, Some(6574));
    assert_eq!(r.counts.max_depth, 4);
    assert_eq!(r.counts.ccd, 10);
    assert_eq!(r.counts.directories, 2);
    assert_eq!(r.offenders.main_sequence[0].directory, "b");
    assert_eq!(r.offenders.deepest_chain.len(), 4);
}

#[test]
fn modularity_is_one_when_every_import_stays_in_its_folder() {
    // a/x->a/y and b/x->b/y: m = 2, inside 2, out_a=in_a=1, out_b=in_b=1:
    // expected 0.25 + 0.25 = 0.5; Q = 1 - 0.5 = 0.5; best = 0.5; metric 1.
    let r = report(&["a/x.ts", "a/y.ts", "b/x.ts", "b/y.ts"], &[(0, 1, EdgeKind::Value), (2, 3, EdgeKind::Value)]);
    assert_close(r.metrics.modularity.score, 1.0, "modularity");
}

#[test]
fn modularity_not_measured_with_one_directory_having_edges() {
    // The second directory has files but no edges in or out.
    let r = report(&["a/x.ts", "a/y.ts", "b/z.ts"], &[(0, 1, EdgeKind::Value)]);
    assert!(r.metrics.modularity.score.is_none());
    assert!(r.metrics.main_sequence.score.is_none());
}

#[test]
fn fan_out_beyond_the_budget_of_fifteen() {
    // f00 imports f01..f20 (20 imports), f01 imports f02: m = 21.
    // Imports beyond 15: 5. fan_out = 1 - 5/21 = 0.761905. One god file.
    let names: Vec<String> = (0..21).map(|i| format!("f{i:02}.ts")).collect();
    let paths: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
    let mut edges: Vec<(u32, u32, EdgeKind)> = (1..=20).map(|i| (0, i, EdgeKind::Value)).collect();
    edges.push((1, 2, EdgeKind::Value));
    let r = report(&paths, &edges);
    assert_close(r.metrics.fan_out.score, 0.761905, "fan_out");
    assert_eq!(r.counts.god_files, 1);
    assert_eq!(r.offenders.fan_out[0].file, "f00.ts");
    assert_eq!(r.offenders.fan_out[0].count, 20);
}

#[test]
fn exactly_fifteen_imports_is_within_budget() {
    let names: Vec<String> = (0..16).map(|i| format!("f{i:02}.ts")).collect();
    let paths: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
    let edges: Vec<(u32, u32, EdgeKind)> = (1..=15).map(|i| (0, i, EdgeKind::Value)).collect();
    let r = report(&paths, &edges);
    assert_close(r.metrics.fan_out.score, 1.0, "fan_out");
    assert_eq!(r.counts.god_files, 0);
}

#[test]
fn depth_of_a_long_chain() {
    // Chain of 8 files: n = 8, longest chain 8 files, free = 2*log2(9) = 2*(3 + 1/8) = 6.25;
    // depth = 6.25 / 8 = 0.78125.
    let names: Vec<String> = (0..8).map(|i| format!("f{i}.ts")).collect();
    let paths: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
    let edges: Vec<(u32, u32, EdgeKind)> = (0..7).map(|i| (i, i + 1, EdgeKind::Value)).collect();
    let r = report(&paths, &edges);
    assert_close(r.metrics.depth.score, 0.78125, "depth");
    assert_eq!(r.counts.max_depth, 8);
}

#[test]
fn depth_of_a_chain_into_a_cycle_group() {
    // Ring r0->r1->r2->r0 and a chain x1->x2->x3->x4->r0: n = 7.
    // Longest chain: x1..x4 (4) + the ring (one step) = 5; free = 2*log2(8) = 6;
    // depth = 1. (Score version 1 counted the ring's 3 files: 7 -> 0.857143.)
    let r = report(
        &["r0.ts", "r1.ts", "r2.ts", "x1.ts", "x2.ts", "x3.ts", "x4.ts"],
        &[(0, 1, EdgeKind::Value), (1, 2, EdgeKind::Value), (2, 0, EdgeKind::Value), (3, 4, EdgeKind::Value), (4, 5, EdgeKind::Value), (5, 6, EdgeKind::Value), (6, 0, EdgeKind::Value)],
    );
    assert_eq!(r.counts.max_depth, 5);
    assert_close(r.metrics.depth.score, 1.0, "depth");
}

#[test]
fn main_sequence_uses_abstractness() {
    // a/x.ts imports b/y.ts. Dir a: Ce=1, Ca=0, I=1, A=0 (exports nothing) -> D=0.
    // Dir b exports 4 declarations, 2 abstract: A = 0.5, I = 0 -> D = |0.5 + 0 - 1| = 0.5.
    // Mean (0*1 + 0.5*1)/2 = 0.25 -> 0.75.
    let g = Graph::new(
        vec!["a/x.ts".into(), "b/y.ts".into()],
        vec![(0, 1, EdgeKind::Value)],
        vec![(0, 0), (4, 2)],
    );
    let r = score(&g, ImportCounts::default());
    assert_close(r.metrics.main_sequence.score, 0.75, "main_sequence");
    assert_eq!(r.offenders.main_sequence[0].directory, "b");
    assert_close(Some(r.offenders.main_sequence[0].abstractness), 0.5, "abstractness");
    // Fully abstract and depended on: on the main sequence, distance 0 -> metric 1.
    let g = Graph::new(
        vec!["a/x.ts".into(), "b/y.ts".into()],
        vec![(0, 1, EdgeKind::Value)],
        vec![(0, 0), (2, 2)],
    );
    let r = score(&g, ImportCounts::default());
    assert_close(r.metrics.main_sequence.score, 1.0, "main_sequence");
}

#[test]
fn weights_are_published() {
    let r = report(&["a.ts"], &[]);
    assert_close(Some(r.metrics.acyclicity.weight), 0.22, "w acyclicity");
    assert_close(Some(r.metrics.modularity.weight), 0.17, "w modularity");
    assert_close(Some(r.metrics.coupling.weight), 0.17, "w coupling");
    assert_close(Some(r.metrics.fan_out.weight), 0.13, "w fan_out");
    assert_close(Some(r.metrics.depth.weight), 0.0, "w depth");
    assert_close(Some(r.metrics.main_sequence.weight), 0.09, "w main_sequence");
    assert_close(Some(r.metrics.boundaries.weight), 0.11, "w boundaries");
    assert_close(Some(r.metrics.dead_code.weight), 0.11, "w dead_code");
}

#[test]
fn depth_counts_a_cycle_group_as_one_step() {
    // a -> b -> c -> a is one cycle group; c -> d -> e hangs below it.
    // The chain is group, d, e: 3 steps (it was 5 files in score version 1).
    // n = 5, free depth 2*log2(6) = 5 -> depth 1.
    let r = report(
        &["a.ts", "b.ts", "c.ts", "d.ts", "e.ts"],
        &[(0, 1, EdgeKind::Value), (1, 2, EdgeKind::Value), (2, 0, EdgeKind::Value), (2, 3, EdgeKind::Value), (3, 4, EdgeKind::Value)],
    );
    assert_eq!(r.counts.max_depth, 3);
    assert_eq!(r.offenders.deepest_chain.len(), 3);
    assert_close(r.metrics.depth.score, 1.0, "depth");
}

#[test]
fn modularity_treats_a_folder_with_subfolders_as_one_module() {
    // Two features, each an index file plus components/ and hooks/; every
    // import stays inside its feature. m = 6.
    // One module per folder: no import stays inside, Q < 0.
    // Cut at f1 | f2: all 6 inside, expected 0.5*0.5 + 0.5*0.5 = 0.5, Q = 0.5.
    // Denominator, from the folders themselves: f1 and f2 have out 2, in 0;
    // components out 1, in 1; hooks out 0, in 2 -> expected 2*(1/36) = 1/18.
    // modularity = 0.5 / (17/18) = 9/17.
    let r = report(
        &[
            "f1/components/a.ts",
            "f1/hooks/h.ts",
            "f1/index.ts",
            "f2/components/b.ts",
            "f2/hooks/g.ts",
            "f2/index.ts",
        ],
        &[(2, 0, EdgeKind::Value), (2, 1, EdgeKind::Value), (0, 1, EdgeKind::Value), (5, 3, EdgeKind::Value), (5, 4, EdgeKind::Value), (3, 4, EdgeKind::Value)],
    );
    assert_close(Some(r.counts.modularity_q), 0.5, "modularity_q");
    assert_close(r.metrics.modularity.score, 9.0 / 17.0, "modularity");
}

#[test]
fn modularity_of_a_trivial_split_stays_low() {
    // big/a and big/b only import across each other (9 imports); tiny/ has
    // one import of its own. m = 10.
    // Per folder: inside 1, expected 0.01, Q = 0.09.
    // Cut at big | tiny: inside 10, expected 0.81 + 0.01, Q = 0.18 — the best
    // cut, and still low: joining two tangled folders does not hide the tangle.
    // modularity = 0.18 / (1 - 0.01) = 0.181818.
    let mut edges = Vec::new();
    for a in 0..3 {
        for b in 3..6 {
            edges.push((a, b, EdgeKind::Value));
        }
    }
    edges.push((6, 7, EdgeKind::Value));
    let r = report(
        &[
            "big/a/1.ts", "big/a/2.ts", "big/a/3.ts", "big/b/1.ts", "big/b/2.ts", "big/b/3.ts",
            "tiny/x.ts", "tiny/y.ts",
        ],
        &edges,
    );
    assert_close(Some(r.counts.modularity_q), 0.18, "modularity_q");
    assert_close(r.metrics.modularity.score, 0.181818, "modularity");
}

#[test]
fn modularity_does_not_depend_on_how_folder_names_sort() {
    // "(shop)" and "+admin" sort before ".", the name of the root; the result
    // must be the same as for folders named f1 and f2.
    let edges = [(2, 0, EdgeKind::Value), (2, 1, EdgeKind::Value), (0, 1, EdgeKind::Value), (5, 3, EdgeKind::Value), (5, 4, EdgeKind::Value), (3, 4, EdgeKind::Value)];
    let r = report(
        &[
            "(shop)/components/a.ts",
            "(shop)/hooks/h.ts",
            "(shop)/index.ts",
            "+admin/components/b.ts",
            "+admin/hooks/g.ts",
            "+admin/index.ts",
        ],
        &edges,
    );
    assert_close(Some(r.counts.modularity_q), 0.5, "modularity_q");
    assert_close(r.metrics.modularity.score, 9.0 / 17.0, "modularity");
}
