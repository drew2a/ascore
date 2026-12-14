//! `compare <base> <head>` with two directories measures the base by the
//! head's `entries`, `packages` and `layers`; the base's own values for those
//! keys are ignored, and its other keys still apply.

mod common;

use std::fs;

use common::{code, report_json, run, stdout, tree};
use tempfile::TempDir;

/// `p/b.ts` imports `p/a.ts` (inside the package), and `x.ts` outside the
/// package imports `p/a.ts`: one violation once `packages = ["/p"]` is set.
const SOURCES: [(&str, &str); 3] = [
    ("p/a.ts", "export const a = 1;\nexport const spare = 2;\n"),
    ("p/b.ts", "import { a } from './a.js';\nexport const b = a;\n"),
    ("x.ts", "import { a } from './p/a.js';\nexport const x = a;\n"),
];

fn with_config(config: Option<&str>, extra: &[(&str, &str)]) -> TempDir {
    let mut files: Vec<(&str, &str)> = SOURCES.to_vec();
    files.extend_from_slice(extra);
    if let Some(config) = config {
        files.push(("ascore.toml", config));
    }
    tree(&files)
}

fn compare(base: &str, head: &str, extra: &[&str]) -> std::process::Output {
    let mut args = vec!["compare", base, head];
    args.extend_from_slice(extra);
    run(&args)
}

fn dirs<'a>(base: &'a TempDir, head: &'a TempDir) -> (&'a str, &'a str) {
    (base.path().to_str().unwrap(), head.path().to_str().unwrap())
}

#[test]
fn rules_introduced_by_the_head_already_violated_by_old_code_do_not_fail() {
    let base = with_config(None, &[]);
    let head = with_config(Some("packages = [\"/p\"]\n"), &[]);
    let (b, h) = dirs(&base, &head);
    let out = compare(b, h, &[]);
    let text = stdout(&out);
    assert_eq!(code(&out), 0, "{text}");
    assert!(text.contains("boundary violations: 1 → 1"), "{text}");
    assert!(text.contains("score: ") && text.contains("(+0, margin 25)"), "{text}");
}

#[test]
fn layers_introduced_by_the_head_are_applied_to_the_base_too() {
    let layers = "[[layers]]\nname = \"low\"\npaths = [\"/p/a.ts\"]\n\n[[layers]]\nname = \"high\"\npaths = [\"/p/b.ts\"]\n";
    // `a` (low) importing `b` (high) breaks the layer order in both trees.
    let sources = [
        ("p/a.ts", "import { b } from './b.js';\nexport const a = b;\n"),
        ("p/b.ts", "export const b = 1;\n"),
    ];
    let base = tree(&sources);
    let mut head_files = sources.to_vec();
    head_files.push(("ascore.toml", layers));
    let head = tree(&head_files);
    let (b, h) = dirs(&base, &head);
    let out = compare(b, h, &[]);
    assert_eq!(code(&out), 0, "{}", stdout(&out));
    assert!(stdout(&out).contains("boundary violations: 1 → 1"), "{}", stdout(&out));
}

#[test]
fn a_head_that_introduces_rules_and_adds_a_violation_fails() {
    let base = with_config(None, &[]);
    let head = with_config(
        Some("packages = [\"/p\"]\n"),
        &[("y.ts", "import { a } from './p/a.js';\nexport const y = a;\n")],
    );
    let (b, h) = dirs(&base, &head);
    let out = compare(b, h, &["--margin", "10000"]);
    let text = stdout(&out);
    assert_eq!(code(&out), 1, "{text}");
    assert!(text.contains("boundary violations: 1 → 2"), "{text}");
    assert!(text.contains("boundary violations went up from 1 to 2"), "{text}");
}

#[test]
fn entries_introduced_by_the_head_on_identical_sources_change_nothing() {
    let base = with_config(None, &[]);
    let head = with_config(Some("entries = [\"/x.ts\", \"/p/b.ts\"]\n"), &[]);
    let (b, h) = dirs(&base, &head);
    let out = compare(b, h, &[]);
    let text = stdout(&out);
    assert_eq!(code(&out), 0, "{text}");
    assert!(text.contains("(+0, margin 25)"), "{text}");
    // `spare` is unused in `p/a.ts` on both sides.
    assert!(text.contains("unused exports: 1 → 1, unreachable files: 0 → 0"), "{text}");
}

#[test]
fn the_bases_own_rules_are_ignored_when_the_head_has_none() {
    let rules = "packages = [\"/p\"]\nentries = [\"/x.ts\"]\n";
    let base = with_config(Some(rules), &[]);
    let head = with_config(None, &[("y.ts", "import { a } from './p/a.js';\nexport const y = a;\n")]);
    let (b, h) = dirs(&base, &head);
    let out = compare(b, h, &["--margin", "10000"]);
    let text = stdout(&out);
    assert_eq!(code(&out), 0, "{text}");
    assert!(!text.contains("boundary violations"), "{text}");
    assert!(!text.contains("unused exports"), "{text}");
}

#[test]
fn the_bases_own_exclude_is_still_honoured() {
    // The base excludes `legacy`, the head does not and has the same files:
    // the base is scored without those files, the head with them.
    let files = [("legacy/old.ts", "import { a } from '../p/a.js';\nexport const old = a;\n")];
    let base = with_config(Some("exclude = [\"legacy\"]\n"), &files);
    let head = with_config(None, &files);
    let (b, h) = dirs(&base, &head);
    let out = compare(b, h, &["--json", "--margin", "10000"]);
    assert_eq!(code(&out), 0, "{}", stdout(&out));
    let verdict: serde_json::Value = serde_json::from_str(&stdout(&out)).unwrap();
    let text = verdict.to_string();
    // The base has 3 files, the head 4: its score differs from the one of an identical tree.
    let same = compare(b, b, &["--json"]);
    let same_verdict: serde_json::Value = serde_json::from_str(&stdout(&same)).unwrap();
    assert_ne!(verdict["head"]["score"], verdict["base"]["score"], "{text}");
    assert_eq!(same_verdict["head"]["score"], same_verdict["base"]["score"]);
}

#[test]
fn a_json_report_side_is_used_as_it_is() {
    // The base report was written from a directory without rules: no boundary
    // violations in it. The head directory has rules and one violation. The
    // report is not re-measured by the head's rules, so the count goes 0 → 1.
    let base_dir = with_config(None, &[]);
    let head = with_config(Some("packages = [\"/p\"]\n"), &[]);
    let report = report_json(base_dir.path());
    assert_eq!(report["counts"]["boundary_violations"], 0);
    let file = tempfile::tempdir().unwrap();
    let base_json = file.path().join("base.json");
    fs::write(&base_json, serde_json::to_string(&report).unwrap()).unwrap();
    let out = compare(base_json.to_str().unwrap(), head.path().to_str().unwrap(), &["--margin", "10000"]);
    let text = stdout(&out);
    assert!(text.contains("boundary violations: 0 → 1"), "{text}");
    assert_eq!(code(&out), 1, "{text}");
}
