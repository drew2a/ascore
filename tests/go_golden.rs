//! A pinned score for a small invented Go module in five layers (`cmd`, `api`,
//! `service`, `store` and `domain`). Each package is one node, so the six nodes
//! and the 8 edges between them were counted by hand.

mod common;

use common::{assert_close, fixture, scan};

// The numbers were taken from the program's own output on this fixture. The
// pin must change only together with `score_version`.
#[test]
fn go_golden_fixture_is_pinned() {
    let r = scan(&fixture("go-golden"));
    assert_eq!(r.score_version, 10);
    assert_eq!(r.score, Some(5865));
    assert_eq!(r.counts.languages["go"], 6);
    assert_eq!(r.counts.files, 6);
    assert_eq!(r.counts.edges, 8);
    assert_eq!(r.counts.external_imports, 1);
    assert_eq!(r.counts.unresolved_relative_imports, 0);
    assert_eq!(r.counts.files_in_cycles, 0);
    assert_close(r.metrics.acyclicity.score, 1.0, "acyclicity");
    assert_close(r.metrics.modularity.score, 0.0, "modularity");
    assert_close(r.metrics.coupling.score, 0.367544, "coupling");
    assert_close(r.metrics.main_sequence.score, 0.5, "main_sequence");
}
