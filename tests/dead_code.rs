//! Dead code: unused exports and files no entry reaches.

mod common;

use common::{assert_close, report_json, tree};
use serde_json::Value;

/// `(file, name)` pairs of the unused exports in the report.
fn unused(report: &Value) -> Vec<(String, String)> {
    report["offenders"]["unused_exports"]
        .as_array()
        .unwrap()
        .iter()
        .map(|o| (o["file"].as_str().unwrap().to_string(), o["name"].as_str().unwrap().to_string()))
        .collect()
}

fn unreachable_files(report: &Value) -> Vec<String> {
    report["offenders"]["unreachable_files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f.as_str().unwrap().to_string())
        .collect()
}

fn names_of(report: &Value, file: &str) -> Vec<String> {
    unused(report).into_iter().filter(|(f, _)| f == file).map(|(_, n)| n).collect()
}

/// The configuration that makes `main.ts` the only entry. Dead code is
/// measured only when `entries` is set.
const MAIN_ENTRY: (&str, &str) = ("ascore.toml", "entries = [\"/main.ts\"]\n");

const TARGET: &str = "export const a = 1;\nexport const b = 2;\nexport default 3;\n";

/// A main file that is the only entry, using `t.ts` through `import_line`.
fn unused_in_target(import_line: &str) -> Vec<String> {
    let dir = tree(&[MAIN_ENTRY, ("main.ts", import_line), ("t.ts", TARGET)]);
    let r = report_json(dir.path());
    assert_eq!(r["counts"]["edges"], 1, "{import_line}");
    names_of(&r, "t.ts")
}

#[test]
fn a_named_import_uses_only_that_name() {
    assert_eq!(unused_in_target("import { a } from './t.js';\nconsole.log(a);\n"), ["b", "default"]);
}

#[test]
fn a_default_import_uses_the_default_export() {
    assert_eq!(unused_in_target("import d from './t.js';\nconsole.log(d);\n"), ["a", "b"]);
}

#[test]
fn a_renamed_import_uses_the_original_name() {
    assert_eq!(unused_in_target("import { a as z } from './t.js';\nconsole.log(z);\n"), ["b", "default"]);
}

#[test]
fn a_re_export_with_a_rename_uses_the_original_name() {
    assert_eq!(unused_in_target("export { a as z } from './t.js';\n"), ["b", "default"]);
}

#[test]
fn a_namespace_import_uses_everything() {
    assert!(unused_in_target("import * as t from './t.js';\nconsole.log(t);\n").is_empty());
}

#[test]
fn an_import_without_names_uses_everything() {
    assert!(unused_in_target("import './t.js';\n").is_empty());
}

#[test]
fn export_star_uses_everything() {
    assert!(unused_in_target("export * from './t.js';\n").is_empty());
}

#[test]
fn a_dynamic_import_uses_everything() {
    assert!(unused_in_target("export const load = () => import('./t.js');\n").is_empty());
}

#[test]
fn a_require_uses_everything() {
    assert!(unused_in_target("const t = require('./t.js');\nconsole.log(t);\n").is_empty());
}

#[test]
fn a_renamed_export_is_known_by_its_new_name() {
    // `export { a as b }` exports `b`, not `a`.
    let target = "const a = 1;\nexport { a as b };\n";
    let used = tree(&[MAIN_ENTRY, ("main.ts", "import { b } from './t.js';\nconsole.log(b);\n"), ("t.ts", target)]);
    assert!(unused(&report_json(used.path())).is_empty());
    let unused_dir = tree(&[MAIN_ENTRY, ("main.ts", "import { a } from './t.js';\nconsole.log(a);\n"), ("t.ts", target)]);
    assert_eq!(unused(&report_json(unused_dir.path())), [("t.ts".to_string(), "b".to_string())]);
}

#[test]
fn an_export_only_a_test_file_uses_is_not_unused_and_adds_no_edge() {
    let files = [
        MAIN_ENTRY,
        ("main.ts", "import { a } from './t.js';\nconsole.log(a);\n"),
        ("t.ts", "export const a = 1;\nexport const b = 2;\n"),
    ];
    let without_test = report_json(tree(&files).path());
    assert_eq!(names_of(&without_test, "t.ts"), ["b"]);

    let mut with = files.to_vec();
    with.push(("t.test.ts", "import { b } from './t.js';\nexport const fromTest = b;\n"));
    let r = report_json(tree(&with).path());
    assert!(unused(&r).is_empty(), "{:?}", unused(&r));
    // The test file is read for its imports and is otherwise not part of the graph.
    assert_eq!(r["counts"]["files"], 2);
    assert_eq!(r["counts"]["edges"], 1);
    assert_eq!(r["counts"]["entries"], 1);
}

#[test]
fn a_test_file_importing_the_whole_target_uses_everything_in_it() {
    let r = report_json(
        tree(&[
            MAIN_ENTRY,
            ("main.ts", "import { a } from './t.js';\nconsole.log(a);\n"),
            ("t.ts", "export const a = 1;\nexport const b = 2;\n"),
            ("t.spec.ts", "import * as t from './t.js';\nconsole.log(t);\n"),
        ])
        .path(),
    );
    assert_eq!(r["counts"]["unused_exports"], 0);
    assert!(unused(&r).is_empty());
}

#[test]
fn without_entries_dead_code_is_not_measured_and_its_counts_are_zero() {
    // `orphan.ts` is unreachable from anywhere and `t.ts` has an unused export,
    // but with no `entries` nothing is judged.
    let dir = tree(&[
        ("main.ts", "import { a } from './t.js';\nconsole.log(a);\n"),
        ("t.ts", "export const a = 1;\nexport const unusedName = 2;\n"),
        ("orphan.ts", "export const o = 1;\n"),
    ]);
    let r = report_json(dir.path());
    assert!(r["metrics"]["dead_code"]["score"].is_null());
    assert_eq!(r["counts"]["unused_exports"], 0);
    assert_eq!(r["counts"]["unreachable_files"], 0);
    assert!(unused(&r).is_empty());
    assert!(unreachable_files(&r).is_empty());
}

#[test]
fn a_file_nobody_imports_is_not_an_entry() {
    // The removed fallback treated `main.ts` as an entry because nothing
    // imports it. With `entries` naming only `t.ts`, `main.ts` is judged.
    let dir = tree(&[
        ("ascore.toml", "entries = [\"/t.ts\"]\n"),
        ("main.ts", "import { a } from './t.js';\nexport const nobodyImportsThis = a;\n"),
        ("t.ts", "export const a = 1;\n"),
    ]);
    let r = report_json(dir.path());
    assert_eq!(r["counts"]["entries"], 1);
    assert_eq!(unreachable_files(&r), ["main.ts"]);
    assert_eq!(unused(&r), [("main.ts".to_string(), "nobodyImportsThis".to_string())]);
}

#[test]
fn without_entries_a_file_losing_its_only_importer_does_not_raise_the_score() {
    let base = tree(&[
        ("a/x.ts", "import { y } from '../b/y.js';\nexport const x = y;\n"),
        ("b/y.ts", "export const y = 1;\n"),
        ("c/z.ts", "import { y } from '../b/y.js';\nexport const z = y;\n"),
    ]);
    // Head: `b/y.ts` loses its importers and becomes dead code, with its export unused.
    let head = tree(&[
        ("a/x.ts", "export const x = 1;\n"),
        ("b/y.ts", "export const y = 1;\n"),
        ("c/z.ts", "import { x } from '../a/x.js';\nexport const z = x;\n"),
    ]);
    let (b, h) = (report_json(base.path()), report_json(head.path()));
    assert!(b["metrics"]["dead_code"]["score"].is_null());
    assert!(h["metrics"]["dead_code"]["score"].is_null());
    assert_eq!(h["counts"]["unused_exports"], 0);
    assert_eq!(h["counts"]["unreachable_files"], 0);
}

#[test]
fn without_entries_test_files_do_not_influence_the_report() {
    let files = [
        ("a/x.ts", "import { y } from '../b/y.js';\nexport const x = y;\n"),
        ("b/y.ts", "export const y = 1;\nexport const spare = 2;\n"),
    ];
    let plain = tree(&files);
    let mut with = files.to_vec();
    with.push(("b/y.test.ts", "import { spare } from './y.js';\nconsole.log(spare);\n"));
    with.push(("a/x.spec.ts", "import * as x from './x.js';\nconsole.log(x);\n"));
    let with = tree(&with);
    let bytes = |dir: &std::path::Path| String::from_utf8(common::run(&[dir.to_str().unwrap(), "--json"]).stdout).unwrap();
    assert_eq!(bytes(plain.path()), bytes(with.path()));
}

#[test]
fn configured_entries_replace_the_default_ones() {
    // Same tree as above, but `t.ts` is declared the only entry: `main.ts`
    // is then a file nothing reaches, and the exports of `t.ts` are not judged.
    let dir = tree(&[
        ("ascore.toml", "entries = [\"/t.ts\"]\n"),
        ("main.ts", "import { a } from './t.js';\nexport const x = a;\n"),
        ("t.ts", "export const a = 1;\nexport const unusedButEntry = 2;\n"),
    ]);
    let r = report_json(dir.path());
    assert_eq!(r["counts"]["entries"], 1);
    assert_eq!(unreachable_files(&r), ["main.ts"]);
    // `main.ts` is not an entry now, so its own unused export is judged.
    assert_eq!(unused(&r), [("main.ts".to_string(), "x".to_string())]);
    assert_eq!(r["counts"]["exported_names"], 1);
}

#[test]
fn a_file_no_entry_reaches_is_unreachable() {
    let dir = tree(&[
        ("ascore.toml", "entries = [\"/main.ts\"]\n"),
        ("main.ts", "import './used.js';\n"),
        ("used.ts", "export const u = 1;\n"),
        ("orphan.ts", "import './used.js';\n"),
    ]);
    let r = report_json(dir.path());
    assert_eq!(unreachable_files(&r), ["orphan.ts"]);
    assert_eq!(r["counts"]["unreachable_files"], 1);
}

#[test]
fn a_type_only_import_makes_a_file_reachable() {
    let dir = tree(&[
        ("ascore.toml", "entries = [\"/main.ts\"]\n"),
        ("main.ts", "import type { T } from './types.js';\nexport const v: T = 1;\n"),
        ("types.ts", "export type T = number;\n"),
    ]);
    assert!(unreachable_files(&report_json(dir.path())).is_empty());
}

#[test]
fn two_files_importing_only_each_other_are_an_unreachable_island() {
    // `main` is the entry; the island files import only each other, so nothing reaches them.
    let dir = tree(&[
        MAIN_ENTRY,
        ("main.ts", "import './used.js';\n"),
        ("used.ts", "export const u = 1;\n"),
        ("island1.ts", "import './island2.js';\nexport const one = 1;\n"),
        ("island2.ts", "import './island1.js';\nexport const two = 2;\n"),
    ]);
    let r = report_json(dir.path());
    assert_eq!(r["counts"]["entries"], 1);
    assert_eq!(unreachable_files(&r), ["island1.ts", "island2.ts"]);
}

#[test]
fn the_metric_counts_unused_exports_and_unreachable_files_over_names_plus_files() {
    // Entry: main.ts. Files: main, t, orphan = 3.
    // Exported names of non-entry files: t.a, t.b, orphan.z = 3.
    // Unused: orphan.z (t.b is used by the orphan, an importing scanned file) = 1.
    // Unreachable: orphan = 1.
    // dead_code = 1 - (1 + 1) / (3 + 3) = 2/3.
    let dir = tree(&[
        ("ascore.toml", "entries = [\"/main.ts\"]\n"),
        ("main.ts", "import { a } from './t.js';\nconsole.log(a);\n"),
        ("t.ts", "export const a = 1;\nexport const b = 2;\n"),
        ("orphan.ts", "import { b } from './t.js';\nexport const z = b;\n"),
    ]);
    let r = report_json(dir.path());
    assert_eq!(r["counts"]["files"], 3);
    assert_eq!(r["counts"]["entries"], 1);
    assert_eq!(r["counts"]["exported_names"], 3);
    assert_eq!(r["counts"]["unused_exports"], 1);
    assert_eq!(r["counts"]["unreachable_files"], 1);
    assert_eq!(unused(&r), [("orphan.ts".to_string(), "z".to_string())]);
    assert_close(r["metrics"]["dead_code"]["score"].as_f64(), 2.0 / 3.0, "dead_code");
    assert_close(r["metrics"]["dead_code"]["weight"].as_f64(), 0.11, "weight");
}

#[test]
fn a_clean_tree_has_a_perfect_dead_code_score() {
    let dir = tree(&[
        MAIN_ENTRY,
        ("main.ts", "import { a } from './t.js';\nconsole.log(a);\n"),
        ("t.ts", "export const a = 1;\n"),
    ]);
    assert_close(report_json(dir.path())["metrics"]["dead_code"]["score"].as_f64(), 1.0, "dead_code");
}

#[test]
fn the_metric_is_not_measured_without_exports_and_files() {
    let dir = tree(&[MAIN_ENTRY, ("README.md", "nothing to scan\n")]);
    let r = report_json(dir.path());
    assert_eq!(r["counts"]["files"], 0);
    assert!(r["metrics"]["dead_code"]["score"].is_null());
}

#[test]
fn unused_exports_are_sorted_by_file_then_name() {
    // Written out of order on purpose.
    let dir = tree(&[
        MAIN_ENTRY,
        ("main.ts", "import { q } from './z.js';\nimport { q as q2 } from './a.js';\nconsole.log(q, q2);\n"),
        ("z.ts", "export const q = 1;\nexport const b = 2;\nexport const a = 3;\n"),
        ("a.ts", "export const q = 1;\nexport const y = 2;\nexport const x = 3;\n"),
    ]);
    let listed = unused(&report_json(dir.path()));
    let expected: Vec<(String, String)> =
        [("a.ts", "x"), ("a.ts", "y"), ("z.ts", "a"), ("z.ts", "b")].iter().map(|(f, n)| (f.to_string(), n.to_string())).collect();
    assert_eq!(listed, expected);
}

#[test]
fn unreachable_files_are_sorted() {
    let dir = tree(&[
        ("ascore.toml", "entries = [\"/main.ts\"]\n"),
        ("main.ts", "export const m = 1;\n"),
        ("zz.ts", "export const z = 1;\n"),
        ("aa.ts", "export const a = 1;\n"),
        ("mm.ts", "export const m = 1;\n"),
    ]);
    assert_eq!(unreachable_files(&report_json(dir.path())), ["aa.ts", "mm.ts", "zz.ts"]);
}

#[test]
fn the_unused_export_list_is_capped_at_fifty_but_the_count_is_not() {
    let mut big = String::new();
    for i in (0..60).rev() {
        big.push_str(&format!("export const n{i:02} = {i};\n"));
    }
    let dir = tree(&[MAIN_ENTRY, ("main.ts", "import { n00 } from './big.js';\nconsole.log(n00);\n"), ("big.ts", &big)]);
    let r = report_json(dir.path());
    assert_eq!(r["counts"]["unused_exports"], 59);
    let listed = unused(&r);
    assert_eq!(listed.len(), 50);
    let expected: Vec<String> = (1..=50).map(|i| format!("n{i:02}")).collect();
    assert_eq!(listed.iter().map(|(_, n)| n.clone()).collect::<Vec<_>>(), expected);
}

#[test]
fn the_unreachable_file_list_is_capped_at_fifty_but_the_count_is_not() {
    let mut files: Vec<(String, String)> = vec![
        ("ascore.toml".into(), "entries = [\"/main.ts\"]\n".into()),
        ("main.ts".into(), "export const m = 1;\n".into()),
    ];
    for i in (0..60).rev() {
        files.push((format!("f{i:02}.ts"), "export const v = 1;\n".into()));
    }
    let refs: Vec<(&str, &str)> = files.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    let r = report_json(tree(&refs).path());
    assert_eq!(r["counts"]["unreachable_files"], 60);
    let listed = unreachable_files(&r);
    let expected: Vec<String> = (0..50).map(|i| format!("f{i:02}.ts")).collect();
    assert_eq!(listed, expected);
}

#[test]
fn files_of_one_go_package_count_as_reached_and_as_using_each_other() {
    let r = report_json(
        tree(&[
            ("go.mod", "module m\n"),
            ("ascore.toml", "entries = [\"/cmd/**/main.go\"]\n"),
            ("cmd/app/main.go", "package main\n\nfunc main() { Run() }\n"),
            ("cmd/app/flags.go", "package main\n\nfunc Run() {}\n"),
        ])
        .path(),
    );
    assert!(unreachable_files(&r).is_empty(), "{:?}", unreachable_files(&r));
    assert!(unused(&r).is_empty(), "{:?}", unused(&r));
}
