//! Boundary rules from `ascore.toml`: packages and layers.

mod common;

use common::{assert_close, code, report_json, run, tree};
use serde_json::Value;

const PACKAGE_RULE: &str = "crosses a package boundary";

type Violation = (String, String, String);

fn violations(report: &Value) -> Vec<Violation> {
    report["offenders"]["boundary_violations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| {
            let text = |key: &str| v[key].as_str().unwrap().to_string();
            (text("from"), text("to"), text("rule"))
        })
        .collect()
}

fn one(from: &str, to: &str, rule: &str) -> Vec<Violation> {
    vec![(from.into(), to.into(), rule.into())]
}

const PACKAGES: &str = "packages = [\"/pkg-a\", \"/pkg-b\"]\n";

#[test]
fn an_importer_outside_every_package_crosses_the_boundary() {
    let dir = tree(&[
        ("ascore.toml", PACKAGES),
        ("pkg-a/a.ts", "export const a = 1;\n"),
        ("loose/x.ts", "import { a } from '../pkg-a/a.js';\nexport const x = a;\n"),
    ]);
    let r = report_json(dir.path());
    assert_eq!(violations(&r), one("loose/x.ts", "pkg-a/a.ts", PACKAGE_RULE));
    assert_eq!(r["counts"]["boundary_violations"], 1);
}

#[test]
fn an_importer_in_another_package_crosses_the_boundary() {
    let dir = tree(&[
        ("ascore.toml", PACKAGES),
        ("pkg-a/a.ts", "export const a = 1;\n"),
        ("pkg-b/b.ts", "import { a } from '../pkg-a/a.js';\nexport const b = a;\n"),
    ]);
    let r = report_json(dir.path());
    assert_eq!(violations(&r), one("pkg-b/b.ts", "pkg-a/a.ts", PACKAGE_RULE));
}

#[test]
fn files_of_one_package_may_import_each_other() {
    let dir = tree(&[
        ("ascore.toml", PACKAGES),
        ("pkg-a/a.ts", "export const a = 1;\n"),
        ("pkg-a/deeper/a2.ts", "import { a } from '../a.js';\nexport const a2 = a;\n"),
    ]);
    let r = report_json(dir.path());
    assert!(violations(&r).is_empty());
    assert_eq!(r["counts"]["edges"], 1);
    assert_close(r["metrics"]["boundaries"]["score"].as_f64(), 1.0, "boundaries");
}

#[test]
fn a_package_may_import_a_file_that_is_in_no_package() {
    let dir = tree(&[
        ("ascore.toml", PACKAGES),
        ("shared/s.ts", "export const s = 1;\n"),
        ("pkg-a/a.ts", "import { s } from '../shared/s.js';\nexport const a = s;\n"),
    ]);
    assert!(violations(&report_json(dir.path())).is_empty());
}

#[test]
fn a_file_belongs_to_the_first_matching_package() {
    // core.ts matches both patterns; the first one makes it part of `core`,
    // so `other.ts` (in the second package) imports across a boundary.
    let files = [
        ("src/core/core.ts", "export const c = 1;\n"),
        ("src/other.ts", "import { c } from './core/core.js';\nexport const o = c;\n"),
    ];
    let mut first_core = files.to_vec();
    first_core.push(("ascore.toml", "packages = [\"/src/core\", \"/src\"]\n"));
    let r = report_json(tree(&first_core).path());
    assert_eq!(violations(&r), one("src/other.ts", "src/core/core.ts", PACKAGE_RULE));

    // With the patterns swapped core.ts belongs to `src`, the same package as other.ts.
    let mut first_src = files.to_vec();
    first_src.push(("ascore.toml", "packages = [\"/src\", \"/src/core\"]\n"));
    assert!(violations(&report_json(tree(&first_src).path())).is_empty());
}

const LAYERS: &str = "[[layers]]\nname = \"logic\"\npaths = [\"/logic\"]\n\n[[layers]]\nname = \"components\"\npaths = [\"/components\"]\n";

#[test]
fn a_higher_layer_may_import_a_lower_one() {
    let dir = tree(&[
        ("ascore.toml", LAYERS),
        ("logic/l.ts", "export const l = 1;\n"),
        ("components/c.ts", "import { l } from '../logic/l.js';\nexport const c = l;\n"),
    ]);
    let r = report_json(dir.path());
    assert!(violations(&r).is_empty());
    assert_close(r["metrics"]["boundaries"]["score"].as_f64(), 1.0, "boundaries");
}

#[test]
fn a_lower_layer_importing_a_higher_one_is_a_violation_named_after_both() {
    let dir = tree(&[
        ("ascore.toml", LAYERS),
        ("components/c.ts", "export const c = 1;\n"),
        ("logic/l.ts", "import { c } from '../components/c.js';\nexport const l = c;\n"),
    ]);
    let r = report_json(dir.path());
    assert_eq!(violations(&r), one("logic/l.ts", "components/c.ts", "logic imports components"));
}

#[test]
fn files_of_one_layer_may_import_each_other() {
    let dir = tree(&[
        ("ascore.toml", LAYERS),
        ("logic/a.ts", "export const a = 1;\n"),
        ("logic/b.ts", "import { a } from './a.js';\nexport const b = a;\n"),
    ]);
    assert!(violations(&report_json(dir.path())).is_empty());
}

#[test]
fn a_file_in_no_layer_is_free_in_both_directions() {
    let dir = tree(&[
        ("ascore.toml", LAYERS),
        ("free/f.ts", "import { c } from '../components/c.js';\nexport const f = c;\n"),
        ("components/c.ts", "export const c = 1;\n"),
        ("logic/l.ts", "import { f } from '../free/f.js';\nexport const l = f;\n"),
    ]);
    assert!(violations(&report_json(dir.path())).is_empty());
}

#[test]
fn a_file_belongs_to_the_first_matching_layer() {
    // x.ts matches both layers and belongs to `first`; y.ts (in a subfolder)
    // matches only `second`. x importing y goes upward, so it is a violation.
    let config = "[[layers]]\nname = \"first\"\npaths = [\"/src/*.ts\"]\n\n[[layers]]\nname = \"second\"\npaths = [\"/src\"]\n";
    let dir = tree(&[
        ("ascore.toml", config),
        ("src/x.ts", "import { y } from './sub/y.js';\nexport const x = y;\n"),
        ("src/sub/y.ts", "export const y = 1;\n"),
    ]);
    let r = report_json(dir.path());
    assert_eq!(violations(&r), one("src/x.ts", "src/sub/y.ts", "first imports second"));
}

#[test]
fn the_package_rule_wins_over_the_layer_rule_on_one_edge() {
    // The edge breaks both rules; it is one violation, with the package text.
    let config = "packages = [\"/low\", \"/high\"]\n\n[[layers]]\nname = \"bottom\"\npaths = [\"/low\"]\n\n[[layers]]\nname = \"top\"\npaths = [\"/high\"]\n";
    let dir = tree(&[
        ("ascore.toml", config),
        ("low/l.ts", "import { h } from '../high/h.js';\nexport const l = h;\n"),
        ("high/h.ts", "export const h = 1;\n"),
    ]);
    let r = report_json(dir.path());
    assert_eq!(violations(&r), one("low/l.ts", "high/h.ts", PACKAGE_RULE));
    assert_eq!(r["counts"]["boundary_violations"], 1);
}

#[test]
fn a_type_only_import_counts() {
    let dir = tree(&[
        ("ascore.toml", PACKAGES),
        ("pkg-a/a.ts", "export type A = number;\n"),
        ("pkg-b/b.ts", "import type { A } from '../pkg-a/a.js';\nexport const b: A = 1;\n"),
    ]);
    let r = report_json(dir.path());
    assert_eq!(r["counts"]["type_only_edges"], 1);
    assert_eq!(violations(&r), one("pkg-b/b.ts", "pkg-a/a.ts", PACKAGE_RULE));
}

#[test]
fn the_metric_is_one_minus_the_root_of_the_violating_share_of_edges() {
    // Four edges: b -> a, c -> a, c -> b inside `p`, and x -> p/a from outside.
    // One of four violates: 1 - sqrt(1/4) = 0.5.
    let dir = tree(&[
        ("ascore.toml", "packages = [\"/p\"]\n"),
        ("p/a.ts", "export const a = 1;\n"),
        ("p/b.ts", "import { a } from './a.js';\nexport const b = a;\n"),
        ("p/c.ts", "import { a } from './a.js';\nimport { b } from './b.js';\nexport const c = a + b;\n"),
        ("x.ts", "import { a } from './p/a.js';\nexport const x = a;\n"),
    ]);
    let r = report_json(dir.path());
    assert_eq!(r["counts"]["edges"], 4);
    assert_eq!(r["counts"]["boundary_violations"], 1);
    assert_close(r["metrics"]["boundaries"]["score"].as_f64(), 0.5, "boundaries");
    assert_close(r["metrics"]["boundaries"]["weight"].as_f64(), 0.11, "weight");
}

#[test]
fn without_rules_the_metric_is_not_measured() {
    let dir = tree(&[
        ("a.ts", "export const a = 1;\n"),
        ("b.ts", "import { a } from './a.js';\nexport const b = a;\n"),
    ]);
    let r = report_json(dir.path());
    assert!(r["metrics"]["boundaries"]["score"].is_null());
    assert_eq!(r["counts"]["boundary_violations"], 0);
}

#[test]
fn rules_on_a_graph_without_edges_are_not_measured() {
    let dir = tree(&[("ascore.toml", PACKAGES), ("pkg-a/a.ts", "export const a = 1;\n")]);
    assert!(report_json(dir.path())["metrics"]["boundaries"]["score"].is_null());
}

#[test]
fn a_bad_pattern_exits_with_two_and_names_the_pattern() {
    let configs = [
        "packages = [\"{a\"]\n",
        "[[layers]]\nname = \"l\"\npaths = [\"{a\"]\n",
        "entries = [\"{a\"]\n",
    ];
    for config in configs {
        let dir = tree(&[("ascore.toml", config), ("src/a.ts", "export const a = 1;\n")]);
        let out = run(&[dir.path().to_str().unwrap()]);
        assert_eq!(code(&out), 2, "{config}");
        assert!(String::from_utf8_lossy(&out.stderr).contains("{a"), "{config}");
    }
}

#[test]
fn violations_are_sorted_by_importer_and_capped_at_fifty() {
    let mut files: Vec<(String, String)> = vec![
        ("ascore.toml".into(), "packages = [\"/p\"]\n".into()),
        ("p/a.ts".into(), "export const a = 1;\n".into()),
    ];
    // Written in descending order so that sorted output cannot be an accident.
    for i in (0..60).rev() {
        files.push((format!("ext/o{i:02}.ts"), "import { a } from '../p/a.js';\nexport const o = a;\n".into()));
    }
    let refs: Vec<(&str, &str)> = files.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    let r = report_json(tree(&refs).path());
    assert_eq!(r["counts"]["boundary_violations"], 60);
    let listed = violations(&r);
    assert_eq!(listed.len(), 50);
    let expected: Vec<String> = (0..50).map(|i| format!("ext/o{i:02}.ts")).collect();
    assert_eq!(listed.iter().map(|v| v.0.clone()).collect::<Vec<_>>(), expected);
}

#[test]
fn violations_with_one_importer_are_sorted_by_target() {
    let dir = tree(&[
        ("ascore.toml", "packages = [\"/p\"]\n"),
        ("p/z.ts", "export const z = 1;\n"),
        ("p/b.ts", "export const b = 1;\n"),
        ("x.ts", "import { z } from './p/z.js';\nimport { b } from './p/b.js';\nexport const x = z + b;\n"),
    ]);
    let listed = violations(&report_json(dir.path()));
    let targets: Vec<&str> = listed.iter().map(|v| v.1.as_str()).collect();
    assert_eq!(targets, vec!["p/b.ts", "p/z.ts"]);
}
