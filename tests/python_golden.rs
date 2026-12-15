//! A pinned score for a small invented Python application: layers api,
//! services, domain, repo and util, one runtime cycle (services.orders <->
//! services.pricing, through an import inside a function), one import under
//! `TYPE_CHECKING`, two external imports and six empty `__init__.py` files
//! that nothing needs.

mod common;

use common::{assert_close, fixture, scan, tree};

// The numbers were taken from the program's own output on this fixture; the
// structure counts were checked by hand: 19 edges, one of them type-only, one
// two-file cycle, `typing` and `logging` as the two external imports.
// The pin must change only together with `score_version`.
#[test]
fn python_golden_fixture_is_pinned() {
    let r = scan(&fixture("python-golden"));
    assert_eq!(r.score_version, 4);
    assert_eq!(r.score, Some(5328));
    assert_eq!(r.counts.files, 20);
    assert_eq!(r.counts.connected_files, 14);
    assert_eq!(r.counts.orphans, 6);
    assert_eq!(r.counts.edges, 19);
    assert_eq!(r.counts.type_only_edges, 1);
    assert_eq!(r.counts.external_imports, 2);
    assert_eq!(r.counts.unresolved_relative_imports, 0);
    assert_eq!(r.counts.cycles, 1);
    assert_eq!(r.counts.files_in_cycles, 2);
    assert_eq!(r.counts.max_depth, 6);
    assert_eq!(r.counts.languages["python"], r.counts.files);
    assert_close(r.metrics.acyclicity.score, 0.622036, "acyclicity");
    assert_close(r.metrics.modularity.score, 0.182119, "modularity");
    assert_close(r.metrics.coupling.score, 0.470642, "coupling");
    assert_close(r.metrics.main_sequence.score, 0.42, "main_sequence");
    assert_eq!(r.offenders.cycles[0].files, vec!["app/services/orders.py", "app/services/pricing.py"]);
}

#[test]
fn a_tree_of_both_languages_counts_both() {
    let dir = tree(&[
        ("a.ts", "import { b } from './b';\nexport const a = b;\n"),
        ("b.ts", "export const b = 1;\n"),
        ("p.py", "import q\n"),
        ("q.py", "def f(): pass\n"),
    ]);
    let r = scan(dir.path());
    assert_eq!(r.counts.files, 4);
    assert_eq!(r.counts.edges, 2);
    assert_eq!(r.counts.languages["ecmascript"], 2);
    assert_eq!(r.counts.languages["python"], 2);
}
