//! `ascore findings`: what is wrong, where, and what the fix is worth.

mod common;

use std::fs;

use common::{code, report_json, run, stdout, tree};
use serde_json::Value;
use tempfile::TempDir;

fn findings(dir: &TempDir, extra: &[&str]) -> Vec<Value> {
    let mut args = vec!["findings", dir.path().to_str().unwrap(), "--json"];
    args.extend_from_slice(extra);
    let out = run(&args);
    assert_eq!(code(&out), 0, "{}", String::from_utf8_lossy(&out.stderr));
    let report: Value = serde_json::from_str(&stdout(&out)).unwrap();
    report["findings"].as_array().unwrap().clone()
}

fn score(dir: &TempDir) -> f64 {
    report_json(dir.path())["score"].as_f64().unwrap()
}

/// The finding promises the score that the tree has after the edit.
fn assert_worth(dir: &TempDir, finding: &Value, path: &str, text: &str) {
    let before = score(dir);
    fs::write(dir.path().join(path), text).unwrap();
    let gained = score(dir) - before;
    let promised = finding["points"].as_f64().unwrap();
    assert!((gained - promised).abs() <= 1.1, "promised {promised}, gained {gained}");
}

/// `b/hub.ts` closes two loops, so one import frees all three files.
fn two_loops() -> TempDir {
    tree(&[
        ("a/one.ts", "import { hub } from '../b/hub.js';\nexport const one = () => hub;\n"),
        ("a/two.ts", "import { one } from './one.js';\nexport const two = () => one;\n"),
        ("b/hub.ts", "// The line counts.\nimport { two } from '../a/two.js';\nexport const hub = () => two;\n"),
        ("b/main.ts", "import { hub } from './hub.js';\nhub();\n"),
    ])
}

#[test]
fn a_cycle_names_its_loop_and_the_import_to_remove() {
    let dir = two_loops();
    let found = findings(&dir, &["--kind", "cycle"]);
    assert_eq!(found.len(), 1, "{found:?}");
    let cycle = &found[0];
    assert_eq!(cycle["files"], serde_json::json!(["a/one.ts", "a/two.ts", "b/hub.ts"]));
    assert_eq!(cycle["loop"].as_array().unwrap().len(), 3);
    let imports = cycle["imports"].as_array().unwrap();
    assert_eq!(imports.len(), 1);
    assert_eq!(imports[0]["frees_files"], 3);
    let from = imports[0]["from"].as_str().unwrap();
    let line = imports[0]["places"][0]["line"].as_u64().unwrap() as usize;
    let text = fs::read_to_string(dir.path().join(from)).unwrap();
    let specifier = imports[0]["places"][0]["specifier"].as_str().unwrap();
    assert!(text.lines().nth(line - 1).unwrap().contains(specifier), "{from}:{line} {specifier}");
    let without: String = text.lines().filter(|text| !text.contains(specifier)).map(|l| format!("{l}\n")).collect();
    assert_worth(&dir, cycle, from, &without);
    assert!(findings(&dir, &["--kind", "cycle"]).is_empty());
}

#[test]
fn an_import_used_only_for_types_needs_only_import_type() {
    let dir = tree(&[
        ("a/one.ts", "import { Two } from '../b/two.js';\nexport class One { two?: Two }\n"),
        ("b/two.ts", "import { One } from '../a/one.js';\nexport class Two extends One {}\n"),
    ]);
    let found = findings(&dir, &["--kind", "potential-cycle"]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0]["imports"][0]["from"], "a/one.ts");
    assert_eq!(found[0]["imports"][0]["only_types"], true);
    assert_worth(&dir, &found[0], "a/one.ts", "import type { Two } from '../b/two.js';\nexport class One { two?: Two }\n");
    assert!(findings(&dir, &[]).is_empty());
}

#[test]
fn a_python_cycle_through_a_package_is_cut_at_the_import_that_runs_it() {
    let dir = tree(&[
        ("pkg/__init__.py", "from app.main import run\n"),
        ("pkg/tool.py", "def tool(): pass\n"),
        ("app/main.py", "import os\nfrom pkg.tool import tool\ndef run(): tool()\n"),
    ]);
    let found = findings(&dir, &["--kind", "cycle"]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0]["files"], serde_json::json!(["app/main.py", "pkg/__init__.py"]));
    assert_eq!(found[0]["imports"].as_array().unwrap().len(), 1);
}

#[test]
fn a_boundary_violation_names_the_line_and_its_worth() {
    let rules = "[[layers]]\nname = \"low\"\npaths = [\"/low\"]\n\n[[layers]]\nname = \"high\"\npaths = [\"/high\"]\n";
    let dir = tree(&[
        ("ascore.toml", rules),
        ("high/x.ts", "import { a } from '../low/a.js';\nexport const x = a;\n"),
        ("high/y.ts", "export const y = 1;\n"),
        ("low/a.ts", "\nimport { y } from '../high/y.js';\nexport const a = y;\n"),
    ]);
    let found = findings(&dir, &["--kind", "boundary-violation"]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0]["files"], serde_json::json!(["low/a.ts", "high/y.ts"]));
    assert_eq!(found[0]["imports"][0]["places"], serde_json::json!([{ "line": 2, "specifier": "../high/y.js" }]));
    assert_worth(&dir, &found[0], "low/a.ts", "export const a = 1;\n");
}

#[test]
fn a_god_file_is_one_finding() {
    let mut files: Vec<(String, String)> =
        (0..18).map(|i| (format!("lib/f{i}.ts"), format!("export const f{i} = 1;\n"))).collect();
    files.push(("main.ts".into(), (0..18).map(|i| format!("import './lib/f{i}.js';\n")).collect()));
    let dir = tree(&files.iter().map(|(name, text)| (name.as_str(), text.as_str())).collect::<Vec<_>>());
    let found = findings(&dir, &["--kind", "god-file"]);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0]["files"], serde_json::json!(["main.ts"]));
    assert_eq!(found[0]["imports"].as_array().unwrap().len(), 18);
    assert!(found[0]["problem"].as_str().unwrap().contains("18 files, 3 over the budget of 15"), "{found:?}");
}

#[test]
fn dead_code_names_files_and_exports() {
    let dir = tree(&[
        ("ascore.toml", "entries = [\"/main.ts\"]\n"),
        ("main.ts", "import { used } from './lib.js';\nused();\n"),
        ("lib.ts", "export const used = () => 1;\nexport const spare = 2;\n"),
        ("old.ts", "export const gone = 1;\n"),
    ]);
    let found = findings(&dir, &[]);
    let of = |kind: &str| found.iter().find(|finding| finding["kind"] == kind).unwrap();
    assert_eq!(found.len(), 2, "{found:?}");
    assert_eq!(of("unused-exports")["names"], serde_json::json!(["spare"]));
    assert_eq!(of("unreachable-file")["files"], serde_json::json!(["old.ts"]));
    assert_worth(&dir, of("unused-exports"), "lib.ts", "const spare = 2;\nexport const used = () => spare;\n");
}

#[test]
fn the_text_is_cut_and_says_so() {
    let dir = two_loops();
    let text = stdout(&run(&["findings", dir.path().to_str().unwrap(), "--limit", "0"]));
    assert!(text.contains("1 more findings are not shown. --limit 1 shows them all."), "{text}");
    let text = stdout(&run(&["findings", dir.path().to_str().unwrap()]));
    assert!(text.contains("1. 3 files import each other") && text.contains(", frees 3 files"), "{text}");
}

#[test]
fn an_import_that_is_lazy_only_to_a_package_can_be_cut() {
    let dir = tree(&[
        ("src/__init__.py", "import main\n"),
        ("main.py", "from pkg.mod import f\ndef g():\n    from src.pkg.mod import f\n"),
        ("src/pkg/__init__.py", "x = 1\n"),
        ("src/pkg/mod.py", "def f(): pass\n"),
    ]);
    let found = findings(&dir, &["--kind", "potential-cycle"]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0]["imports"].as_array().unwrap().len(), 1);
}

#[test]
fn deleting_an_unreachable_file_takes_its_used_names_along() {
    let names: String = (0..40).map(|i| format!("export type T{i} = {i};\n")).collect();
    let dir = tree(&[
        ("ascore.toml", "entries = [\"/main.ts\"]\n"),
        ("main.ts", "import { used } from './lib.js';\nused();\n"),
        ("lib.ts", "export const used = () => 1;\n"),
        ("old.ts", &names),
        ("old2.ts", "import * as old from './old.js';\nexport const o = old;\n"),
    ]);
    let found = findings(&dir, &["--kind", "unreachable-file"]);
    let points = |file: &str| {
        found.iter().find(|finding| finding["files"][0] == file).unwrap()["points"].as_f64().unwrap()
    };
    assert!(points("old.ts") < 0.0 && points("old2.ts") > 0.0, "{found:?}");
}

#[test]
fn only_python_is_told_that_an_import_inside_a_function_costs_half() {
    let hint = "into a function";
    let python = tree(&[("a.py", "import b\n"), ("b.py", "import a\n")]);
    assert!(findings(&python, &[])[0]["fix"].as_str().unwrap().contains(hint));
    assert!(!findings(&two_loops(), &[])[0]["fix"].as_str().unwrap().contains(hint));
}

#[test]
fn a_finding_on_a_go_package_names_the_file_and_the_line_of_the_import() {
    let rules = "[[layers]]\nname = \"low\"\npaths = [\"/lib\"]\n\n[[layers]]\nname = \"high\"\npaths = [\"/top\"]\n";
    let dir = tree(&[
        ("go.mod", "module m\n"),
        ("ascore.toml", rules),
        ("lib/a.go", "package lib\n"),
        ("lib/b.go", "package lib\nimport \"m/top\"\n"),
        ("top/x.go", "package top\n"),
        ("top/y.go", "package top\n"),
    ]);
    let found = findings(&dir, &["--kind", "boundary-violation"]);
    assert_eq!(report_json(dir.path())["counts"]["boundary_violations"], 1);
    assert_eq!(found.len(), 1, "{found:?}");
    let place = &found[0]["imports"][0]["places"][0];
    assert_eq!((place["file"].as_str(), place["line"].as_u64()), (Some("lib/b.go"), Some(2)));
}
