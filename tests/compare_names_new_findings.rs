//! `compare` names every new finding, also past the cut of the report's lists.

mod common;

use std::fs;

use common::{code, report_json, run, stdout, tree};
use tempfile::TempDir;

fn compare(base: &str, head: &str, extra: &[&str]) -> std::process::Output {
    let mut args = vec!["compare", base, head];
    args.extend_from_slice(extra);
    run(&args)
}

fn path(dir: &TempDir) -> &str {
    dir.path().to_str().unwrap()
}

/// 55 files of the lower layer import the higher one, plus the `extra` files.
fn layer_violations(extra: &[&str]) -> TempDir {
    let mut names: Vec<String> = (0..55).map(|i| format!("low/a{i:02}.ts")).collect();
    names.extend(extra.iter().map(|name| name.to_string()));
    let rules = "[[layers]]\nname = \"low\"\npaths = [\"/low\"]\n\n[[layers]]\nname = \"high\"\npaths = [\"/high\"]\n";
    let mut files = vec![("ascore.toml", rules), ("high/x.ts", "export const x = 1;\n")];
    files.extend(names.iter().map(|name| (name.as_str(), "import { x } from '../high/x.js';\nconsole.log(x);\n")));
    tree(&files)
}

/// `count` pairs of files that import each other.
fn pairs(count: usize) -> TempDir {
    let files: Vec<(String, String)> = (0..count)
        .flat_map(|i| {
            let file = |name, other| (format!("p{i:02}/{name}.ts"), format!("import './{other}.js';\n"));
            [file("a", "b"), file("b", "a")]
        })
        .collect();
    tree(&files.iter().map(|(name, text)| (name.as_str(), text.as_str())).collect::<Vec<_>>())
}

#[test]
fn a_violation_past_the_cut_is_named() {
    let (base, head) = (layer_violations(&[]), layer_violations(&["low/zz.ts"]));
    let out = compare(path(&base), path(&head), &[]);
    let text = stdout(&out);
    assert_eq!(code(&out), 1, "{text}");
    assert!(text.contains("new boundary violations:\n  low/zz.ts → high/x.ts (low imports high)\nFAIL"), "{text}");
}

#[test]
fn a_cycle_file_past_the_listed_groups_is_named() {
    let (base, head) = (pairs(12), pairs(13));
    let text = stdout(&compare(path(&base), path(&head), &[]));
    assert!(text.contains("files new in a cycle:\n  p12/a.ts\n  p12/b.ts\n"), "{text}");
    assert!(!text.contains("p11/"), "{text}");
}

#[test]
fn the_text_is_cut_and_the_json_is_not() {
    let (base, head) = (pairs(1), pairs(31));
    let text = stdout(&compare(path(&base), path(&head), &[]));
    assert!(text.contains("  … and 10 more (--json lists them)\n"), "{text}");
    let json: serde_json::Value =
        serde_json::from_str(&stdout(&compare(path(&base), path(&head), &["--json"]))).unwrap();
    assert_eq!(json["files_new_in_cycles"].as_array().unwrap().len(), 60);
    assert_eq!(json["lists_complete"], true);
}

#[test]
fn a_cut_report_read_from_a_file_is_said_to_be_incomplete() {
    let (base, head) = (layer_violations(&[]), layer_violations(&["low/zz.ts"]));
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("base.json");
    fs::write(&file, report_json(base.path()).to_string()).unwrap();
    let text = stdout(&compare(file.to_str().unwrap(), path(&head), &[]));
    assert!(text.contains("new boundary violations:\n  (this list may be incomplete"), "{text}");
}

#[test]
fn a_report_read_from_a_file_that_names_everything_is_complete() {
    let (base, head) = (pairs(2), pairs(13));
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("base.json");
    fs::write(&file, report_json(base.path()).to_string()).unwrap();
    let text = stdout(&compare(file.to_str().unwrap(), path(&head), &[]));
    assert!(text.contains("  p12/b.ts\n"), "{text}");
    assert!(!text.contains("incomplete"), "{text}");
}

#[test]
fn files_of_a_cycle_through_a_lazy_import_are_named_and_do_not_fail_by_themselves() {
    let files = |b| [("p/x/a.py", "import p.y.b\n"), ("p/y/b.py", b)];
    let base = tree(&files("def f():\n    pass\n"));
    let head = tree(&files("def f():\n    import p.x.a\n"));
    let out = compare(path(&base), path(&head), &["--margin", "10000"]);
    let text = stdout(&out);
    assert_eq!(code(&out), 0, "{text}");
    assert!(text.contains("files in cycles, lazy and unmarked type imports included: 0 → 2\n"), "{text}");
    assert!(text.contains("(it lowers the score only):\n  p/x/a.py\n  p/y/b.py\n"), "{text}");
}

#[test]
fn a_lazy_cycle_of_a_base_read_from_a_file_is_not_called_new_when_it_becomes_real() {
    let base = tree(&[("c.py", "import d\n"), ("d.py", "def f():\n    import c\n")]);
    let head = tree(&[("c.py", "import d\n"), ("d.py", "import c\n")]);
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("base.json");
    fs::write(&file, report_json(base.path()).to_string()).unwrap();
    let out = compare(file.to_str().unwrap(), path(&head), &["--json"]);
    let json: serde_json::Value = serde_json::from_str(&stdout(&out)).unwrap();
    assert_eq!(json["files_new_in_cycles"], serde_json::json!(["c.py", "d.py"]));
    assert_eq!(json["files_new_in_potential_cycles"], serde_json::json!([]));
    assert_eq!(json["lists_complete"], false);
}
