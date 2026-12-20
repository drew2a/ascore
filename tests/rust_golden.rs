//! A pinned score for a small invented Rust crate: one cycle
//! (services::orders <-> services::pricing), a re-export at the crate root
//! and one in `domain`, and two `mod.rs` files that only declare modules and
//! are not files of the graph.

mod common;

use common::{assert_close, fixture, scan};

// The numbers were taken from the program's own output on this fixture; the
// edges were checked by hand. The pin must change only together with
// `score_version`.
#[test]
fn rust_golden_fixture_is_pinned() {
    let r = scan(&fixture("rust-golden"));
    assert_eq!(r.score_version, 10);
    assert_eq!(r.score, Some(5303));
    assert_eq!(r.counts.languages["rust"], 9);
    assert_eq!(r.counts.files, 9);
    assert_eq!(r.counts.edges, 10);
    assert_eq!(r.counts.external_imports, 1);
    assert_eq!(r.counts.unresolved_relative_imports, 0);
    assert_eq!(r.counts.files_in_cycles, 2);
    assert_close(r.metrics.acyclicity.score, 0.528595, "acyclicity");
    assert_close(r.metrics.modularity.score, 0.210526, "modularity");
    assert_close(r.metrics.coupling.score, 0.459938, "coupling");
    assert_close(r.metrics.main_sequence.score, 0.592593, "main_sequence");
}
