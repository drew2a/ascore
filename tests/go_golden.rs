//! A pinned score for a small invented Go module in five layers (`cmd`, `api`,
//! `service`, `store` and `domain`). A package of two files is imported by
//! two edges, one to each file; the 18 edges were counted by hand.

mod common;

use common::{assert_close, fixture, scan};

// The numbers were taken from the program's own output on this fixture. The
// pin must change only together with `score_version`.
#[test]
fn go_golden_fixture_is_pinned() {
    let r = scan(&fixture("go-golden"));
    assert_eq!(r.score_version, 9);
    assert_eq!(r.score, Some(6111));
    assert_eq!(r.counts.languages["go"], 10);
    assert_eq!(r.counts.files, 10);
    assert_eq!(r.counts.edges, 18);
    assert_eq!(r.counts.external_imports, 1);
    assert_eq!(r.counts.unresolved_relative_imports, 0);
    assert_eq!(r.counts.files_in_cycles, 0);
    assert_close(r.metrics.acyclicity.score, 1.0, "acyclicity");
    assert_close(r.metrics.modularity.score, 0.0, "modularity");
    assert_close(r.metrics.coupling.score, 0.462516, "coupling");
    assert_close(r.metrics.main_sequence.score, 0.533333, "main_sequence");
}
