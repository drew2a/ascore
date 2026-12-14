//! Fixture code bases on disk, each with hand-derived expectations.

mod common;

use common::{assert_close, fixture, scan};

#[test]
fn cycle_fixture() {
    // Files: main -> cart, main -> order, cart -> order, order -> cart, order -> tax.
    // n = 4, m = 5; group {cart, order}: runtime edges inside 2 -> cycles = 2 - 2 + 1 = 1.
    // acyclicity = 1 - sqrt(2/4) = 0.292893.
    // Reach: main 3, cart 2, order 2, tax 0 -> mean 7/4, ccd = 7 + 4 = 11.
    // Longest chain: main (1) + group (one step) + tax (1) = 3.
    let r = scan(&fixture("cycle"));
    assert_eq!(r.counts.files, 4);
    assert_eq!(r.counts.edges, 5);
    assert_eq!(r.counts.cycles, 1);
    assert_eq!(r.counts.cycle_groups, 1);
    assert_eq!(r.counts.files_in_cycles, 2);
    assert_close(r.metrics.acyclicity.score, 0.292893, "acyclicity");
    assert_eq!(r.counts.max_depth, 3);
    assert_eq!(r.counts.ccd, 11);
    assert_eq!(r.offenders.cycles.len(), 1);
    assert_eq!(r.offenders.cycles[0].files, vec!["src/cart/cart.ts", "src/orders/order.ts"]);
}

#[test]
fn layered_fixture() {
    // Edges: page -> button, cart-service, catalog-service; cart-service -> cart, product;
    // catalog-service -> product; cart -> product. n = 6, m = 7, no cycles.
    // Reach 5,2,1,1,0,0 -> mean 1.5, propagation 1.5/5 = 0.3, coupling 1 - sqrt(0.3) = 0.452277.
    // Longest chain page -> cart-service -> cart -> product = 4, free 2*log2(7) = 5.5 -> depth 1.
    // Modularity: m = 7, inside 2; out ui 3 / in 1, services 3 / 2, domain 1 / 4;
    //   expected 13/49; Q = 2/7 - 13/49 = 1/49; best 36/49 -> 1/36 = 0.027778.
    //   No cut of the tree does better: one module around src has Q = 0.
    // Main sequence: ui D 0 (I 1), services D 1/3 (I 2/3), domain D 1 (I 0), no abstractions;
    //   weighted by 2 files each: (0 + 2/3 + 2)/6 = 0.444444 -> 0.555556.
    // Dead code: page is the only entry and reaches all; the 5 exported names of the other files are all used,
    //   so dead_code = 1 - 0/(5 + 6) = 1. Boundaries: no rules, not measured, its 0.10 is shared.
    // Measured weights: 0.20 + 0.16 + 0.16 + 0.12 + 0.08 + 0.08 + 0.10 = 0.90.
    // score = (0.20 + 0.16*0.027778 + 0.16*0.452277 + 0.12 + 0.08 + 0.08*0.555556 + 0.10) / 0.90
    //       = 0.621253 / 0.90 = 0.690281 -> 6903.
    let r = scan(&fixture("layered"));
    assert_eq!(r.counts.files, 6);
    assert_eq!(r.counts.edges, 7);
    assert_eq!(r.counts.cycles, 0);
    assert_eq!(r.counts.max_depth, 4);
    assert_close(r.metrics.acyclicity.score, 1.0, "acyclicity");
    assert_close(r.metrics.modularity.score, 0.027778, "modularity");
    assert_close(r.metrics.coupling.score, 0.452277, "coupling");
    assert_close(r.metrics.fan_out.score, 1.0, "fan_out");
    assert_close(r.metrics.depth.score, 1.0, "depth");
    assert_close(r.metrics.main_sequence.score, 0.555556, "main_sequence");
    assert_close(r.metrics.dead_code.score, 1.0, "dead_code");
    assert!(r.metrics.boundaries.score.is_none());
    assert_eq!(r.score, 6903);
    assert!(r.offenders.cycles.is_empty());
}

#[test]
fn god_module_fixture() {
    // app imports 17 feature files: m = 17, excess over 15 = 2, fan_out = 1 - 2/17 = 0.882353.
    // Reach app = 17, mean 17/18, propagation 1/18, coupling 1 - sqrt(1/18) = 0.764298.
    // Modularity: no import stays in a folder, Q = 0 - 0 -> 0; one module
    //   around both folders has Q = 0 as well.
    // Main sequence: src D 0 (I 1), features D 1 (I 0): mean 17/18 -> 0.055556.
    // Dead code: app is the only entry; the features are imported without names, which uses them whole;
    //   dead_code = 1 - 0/(17 + 18) = 1. No rules, so the boundaries weight is shared.
    // score = (0.20 + 0 + 0.16*0.764298 + 0.12*0.882353 + 0.08 + 0.08*0.055556 + 0.10) / 0.90
    //       = 0.612615 / 0.90 = 0.680683 -> 6807.
    let r = scan(&fixture("god-module"));
    assert_eq!(r.counts.files, 18);
    assert_eq!(r.counts.edges, 17);
    assert_eq!(r.counts.god_files, 1);
    assert_eq!(r.offenders.fan_out[0].file, "src/app.ts");
    assert_eq!(r.offenders.fan_out[0].count, 17);
    assert_close(r.metrics.fan_out.score, 0.882353, "fan_out");
    assert_close(r.metrics.coupling.score, 0.764298, "coupling");
    assert_close(r.metrics.modularity.score, 0.0, "modularity");
    assert_close(r.metrics.main_sequence.score, 0.055556, "main_sequence");
    assert_close(r.metrics.dead_code.score, 1.0, "dead_code");
    assert_eq!(r.score, 6807);
}

#[test]
fn a_layered_app_beats_a_cyclic_one() {
    let layered = scan(&fixture("layered"));
    let cyclic = scan(&fixture("cycle"));
    assert!(layered.score > cyclic.score, "{} vs {}", layered.score, cyclic.score);
    assert!(layered.metrics.acyclicity.score > cyclic.metrics.acyclicity.score);
}
