//! A pinned score for a slightly larger invented shop app: several folders,
//! one cycle (catalog-service <-> pricing-service), type-only imports, a
//! tsconfig `paths` alias, an index file, a re-export, a dynamic import, a
//! `require`, external imports and one orphan script.

mod common;

use common::{assert_close, fixture, scan};

// These numbers were taken from the program's own output on this fixture, not
// derived by hand (the structure counts below were checked by hand: 34 edges,
// 6 of them type-only, one two-file cycle). The fixture sets no `entries`, so dead code is
// not measured; the score agrees with the pinned sub-metrics: (0.2*0.691393 + 0.16*0.27 +
// 0.16*0.481302 + 0.12*1 + 0.08*1 + 0.08*0.550907) / 0.80 = 0.5890. The pin must change only together
// with `score_version`: a different number for the same tree is a different
// formula and must be announced as one.
#[test]
fn golden_fixture_is_pinned() {
    let r = scan(&fixture("golden"));
    assert_eq!(r.score_version, 10);
    assert_eq!(r.score, Some(5890));
    assert_eq!(r.counts.files, 22);
    assert_eq!(r.counts.connected_files, 21);
    assert_eq!(r.counts.orphans, 1);
    assert_eq!(r.counts.edges, 34);
    assert_eq!(r.counts.type_only_edges, 6);
    assert_eq!(r.counts.external_imports, 2);
    assert_eq!(r.counts.unresolved_relative_imports, 0);
    assert_eq!(r.counts.cycles, 1);
    assert_eq!(r.counts.cycle_groups, 1);
    assert_eq!(r.counts.files_in_cycles, 2);
    assert_eq!(r.counts.max_depth, 8);
    assert_eq!(r.counts.god_files, 0);
    assert_eq!(r.counts.languages["ecmascript"], r.counts.files);
    assert_eq!(r.counts.ccd, 134);
    assert_eq!(r.counts.unused_exports, 0);
    assert_eq!(r.counts.unreachable_files, 0);
    assert!(r.metrics.dead_code.score.is_none());
    assert!(r.metrics.boundaries.score.is_none());
    assert_close(r.metrics.acyclicity.score, 0.691393, "acyclicity");
    assert_close(r.metrics.modularity.score, 0.27, "modularity");
    assert_close(r.metrics.coupling.score, 0.481302, "coupling");
    assert_close(r.metrics.main_sequence.score, 0.550907, "main_sequence");
    assert_eq!(
        r.offenders.cycles[0].files,
        vec!["src/services/catalog-service.ts", "src/services/pricing-service.ts"]
    );
}
