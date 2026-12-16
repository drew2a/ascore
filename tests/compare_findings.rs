//! `compare --findings`: only what the head adds, and how to undo it.

mod common;

use std::fs;

use common::{code, copy_dir, report_json, run, stdout, tree, write_tree};
use serde_json::{json, Value};
use tempfile::TempDir;

fn path(dir: &TempDir) -> &str {
    dir.path().to_str().unwrap()
}

/// A copy of `base` with some files written over it.
fn changed(base: &TempDir, files: &[(&str, &str)]) -> TempDir {
    let head = tempfile::tempdir().unwrap();
    copy_dir(base.path(), head.path());
    write_tree(head.path(), files);
    head
}

fn added(base: &TempDir, head: &TempDir) -> Vec<Value> {
    let out = run(&["compare", path(base), path(head), "--findings", "--json"]);
    assert!(code(&out) < 2, "{}", String::from_utf8_lossy(&out.stderr));
    let value: Value = serde_json::from_str(&stdout(&out)).unwrap();
    value["findings"].as_array().unwrap().clone()
}

/// `a` and `b` import each other; `c` imports `a`.
fn old_cycle() -> TempDir {
    tree(&[
        ("a.ts", "import './b.js';\n"),
        ("b.ts", "import './a.js';\n"),
        ("c.ts", "import './a.js';\n"),
    ])
}

#[test]
fn what_the_base_has_is_not_listed() {
    let base = old_cycle();
    let head = changed(&base, &[("d.ts", "import './c.js';\n")]);
    assert_eq!(added(&base, &head), Vec::<Value>::new());
    let text = stdout(&run(&["compare", path(&base), path(&head), "--findings"]));
    assert!(text.contains("\nThe head adds no findings."), "{text}");
}

#[test]
fn a_grown_cycle_names_only_the_new_import() {
    let base = old_cycle();
    let head = changed(&base, &[("b.ts", "import './a.js';\nimport './c.js';\n")]);
    let found = added(&base, &head);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0]["kind"], "cycle");
    assert_eq!(found[0]["files"], json!(["a.ts", "b.ts", "c.ts"]));
    assert_eq!(found[0]["loop"].as_array().unwrap().len(), 3);
    let imports = found[0]["imports"].as_array().unwrap();
    assert_eq!(imports.len(), 1, "{imports:?}");
    assert_eq!((&imports[0]["from"], &imports[0]["to"]), (&json!("b.ts"), &json!("c.ts")));
    assert_eq!(imports[0]["places"][0]["line"], 2);
    let gained = score(&base) - score(&head);
    assert!((found[0]["points"].as_f64().unwrap() - gained).abs() <= 1.1, "{found:?}, gained {gained}");
}

#[test]
fn an_import_that_starts_to_run_at_load_is_new() {
    let base = tree(&[("c.py", "import d\n"), ("d.py", "def f():\n    import c\n")]);
    let head = changed(&base, &[("d.py", "import c\n")]);
    let found = added(&base, &head);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0]["kind"], "cycle");
    assert_eq!(found[0]["imports"][0]["from"], "d.py");
}

#[test]
fn a_load_time_import_that_closes_a_loop_through_an_old_lazy_one_is_named() {
    let base = tree(&[("c.py", "x = 1\n"), ("d.py", "def f():\n    import c\n")]);
    let head = changed(&base, &[("c.py", "import d\n")]);
    let found = added(&base, &head);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0]["kind"], "potential-cycle");
    assert_eq!(found[0]["imports"].as_array().unwrap().len(), 1);
    assert_eq!(found[0]["imports"][0]["from"], "c.py");
}

fn score(dir: &TempDir) -> f64 {
    report_json(dir.path())["score"].as_f64().unwrap()
}

#[test]
fn a_new_package_file_is_blamed_and_not_the_old_import_that_runs_it() {
    let base = tree(&[
        ("app/a.py", "import util\n"),
        ("app/b.py", "x = 1\n"),
        ("util.py", "import app.b\n"),
        ("util2.py", "import app.b\n"),
    ]);
    let head = changed(&base, &[("app/__init__.py", "import util\nimport util2\n")]);
    let found = added(&base, &head);
    let from: Vec<&Value> =
        found.iter().flat_map(|finding| finding["imports"].as_array().unwrap()).map(|import| &import["from"]).collect();
    assert_eq!(from, ["app/__init__.py", "app/__init__.py"], "{found:?}");
}

#[test]
fn an_import_that_the_base_has_more_weakly_goes_back_to_that() {
    let ts = [("b.ts", "import './a.js';\nexport type T = 1;\nexport const f = 1;\n"), ("a.ts", "import type { T } from './b.js';\nexport const x: T = 1;\n")];
    let py = [("b.py", "import a\n"), ("a.py", "def f():\n    import b\n")];
    for (base, file, text) in [
        (tree(&ts), "a.ts", "import type { T } from './b.js';\nimport { f } from './b.js';\nexport const x: T = f;\n"),
        (tree(&py), "a.py", "import b\ndef f():\n    import b\n"),
    ] {
        let head = changed(&base, &[(file, text)]);
        let found = added(&base, &head);
        assert_eq!(found.len(), 1, "{found:?}");
        let import = &found[0]["imports"][0];
        assert_eq!(import["weaker_in_base"], true);
        let text = stdout(&run(&["compare", path(&base), path(&head), "--findings"]));
        assert!(text.contains("going back to that is enough"), "{text}");
        let gained = score(&base) - score(&head);
        assert!((found[0]["points"].as_f64().unwrap() - gained).abs() <= 1.1, "{found:?}, gained {gained}");
    }
}

#[test]
fn a_lazy_import_inside_an_old_cycle_is_not_listed() {
    let base = tree(&[("a.py", "import b\n"), ("b.py", "import c\n"), ("c.py", "import a\n")]);
    let head = changed(&base, &[("a.py", "import b\ndef f():\n    import c\n")]);
    assert_eq!(added(&base, &head), Vec::<Value>::new());
}

#[test]
fn a_specifier_cannot_write_a_line_of_its_own() {
    let base = tree(&[("a.ts", "export {};\n"), ("b.ts", "import './a.js';\n")]);
    let head = changed(&base, &[("a.ts", "import './b.js?x\\n```\\n::error::boo';\n")]);
    let text = stdout(&run(&["compare", path(&base), path(&head), "--findings"]));
    assert!(text.contains("`./b.js?x\\n```\\n::error::boo`"), "{text}");
}

#[test]
fn a_new_violation_and_new_dead_code_are_listed_without_the_old() {
    let rules = "entries = [\"/high/main.ts\"]\n[[layers]]\nname = \"low\"\npaths = [\"/low\"]\n[[layers]]\nname = \"high\"\npaths = [\"/high\"]\n";
    let base = tree(&[
        ("high/main.ts", "import { a } from '../low/a.js';\nimport { x } from './x.js';\na(x);\n"),
        ("high/x.ts", "export const x = 1;\nexport const old = 1;\n"),
        ("low/a.ts", "import { x } from '../high/x.js';\nexport const a = () => x;\n"),
    ]);
    // The rules of the head hold for both sides.
    let head = changed(&base, &[
        ("ascore.toml", rules),
        ("high/x.ts", "export const x = 1;\nexport const old = 1;\nexport const fresh = 1;\n"),
        ("low/b.ts", "import { x } from '../high/x.js';\nconsole.log(x);\n"),
    ]);
    let found = added(&base, &head);
    let of = |kind: &str| found.iter().filter(|finding| finding["kind"] == kind).collect::<Vec<_>>();
    assert_eq!(found.len(), 3, "{found:?}");
    assert_eq!(of("boundary-violation")[0]["files"], json!(["low/b.ts", "high/x.ts"]));
    assert_eq!(of("unreachable-file")[0]["files"], json!(["low/b.ts"]));
    assert_eq!(of("unused-exports")[0]["names"], json!(["fresh"]));
}

#[test]
fn a_god_file_that_grew_names_the_new_imports() {
    let hub = |count: usize| (0..count).map(|i| format!("import './p{i:02}.js';\n")).collect::<String>();
    let mut files: Vec<(String, String)> = (0..20).map(|i| (format!("p{i:02}.ts"), String::new())).collect();
    files.push(("hub.ts".to_string(), hub(16)));
    let base = tree(&files.iter().map(|(name, text)| (name.as_str(), text.as_str())).collect::<Vec<_>>());
    assert_eq!(added(&base, &changed(&base, &[("hub.ts", &hub(15))])).len(), 0);
    let head = changed(&base, &[("hub.ts", &hub(18))]);
    let found = added(&base, &head);
    assert_eq!(found.len(), 1, "{found:?}");
    let to: Vec<&Value> = found[0]["imports"].as_array().unwrap().iter().map(|import| &import["to"]).collect();
    assert_eq!(to, [&json!("p16.ts"), &json!("p17.ts")]);
    let text = stdout(&run(&["compare", path(&base), path(&head), "--findings"]));
    assert!(text.contains("3 over the budget of 15. The base imports 16."), "{text}");
    assert!(text.contains("   - hub.ts imports p17.ts: line 18 `./p17.js`\n"), "{text}");
}

#[test]
fn a_report_read_from_a_file_is_refused() {
    let base = old_cycle();
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("base.json");
    fs::write(&file, report_json(base.path()).to_string()).unwrap();
    let out = run(&["compare", file.to_str().unwrap(), path(&base), "--findings"]);
    assert_eq!(code(&out), 2);
    assert!(String::from_utf8_lossy(&out.stderr).contains("needs two directories"));
}
