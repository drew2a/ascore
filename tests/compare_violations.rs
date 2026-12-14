//! `compare` and boundary violations, and the dead-code line of its output.

mod common;

use std::fs;

use common::{code, report_json, run, stdout, tree};
use serde_json::Value;
use tempfile::TempDir;

const RULES: &str = "packages = [\"/p\"]\n";

/// A clean tree: `p/b.ts` imports `p/a.ts`, both inside the package.
fn base_files() -> Vec<(&'static str, &'static str)> {
    vec![
        ("ascore.toml", RULES),
        ("p/a.ts", "export const a = 1;\n"),
        ("p/b.ts", "import { a } from './a.js';\nexport const b = a;\n"),
    ]
}

/// The clean tree plus one file outside the package that imports into it.
fn head_files(config: &'static str) -> Vec<(&'static str, &'static str)> {
    let mut files = base_files();
    files[0] = ("ascore.toml", config);
    files.push(("x.ts", "import { a } from './p/a.js';\nexport const x = a;\n"));
    files
}

fn base_and_head(config: &'static str) -> (TempDir, TempDir) {
    (tree(&base_files()), tree(&head_files(config)))
}

fn compare_out(base: &TempDir, head: &TempDir, extra: &[&str]) -> std::process::Output {
    let mut args = vec!["compare", base.path().to_str().unwrap(), head.path().to_str().unwrap(), "--margin", "10000"];
    args.extend_from_slice(extra);
    run(&args)
}

#[test]
fn more_boundary_violations_fail_with_the_exact_message() {
    let (base, head) = base_and_head(RULES);
    let out = compare_out(&base, &head, &[]);
    assert_eq!(code(&out), 1, "{}", stdout(&out));
    assert!(
        stdout(&out).contains("boundary violations went up from 0 to 1 (--allow-new-violations permits this)"),
        "{}",
        stdout(&out)
    );
    assert!(stdout(&out).contains("FAIL"));
}

#[test]
fn the_flag_permits_new_violations() {
    let (base, head) = base_and_head(RULES);
    let out = compare_out(&base, &head, &["--allow-new-violations"]);
    assert_eq!(code(&out), 0, "{}", stdout(&out));
}

#[test]
fn the_heads_ascore_toml_permits_new_violations() {
    let (base, head) = base_and_head("packages = [\"/p\"]\n\n[compare]\nallow_new_violations = true\n");
    let out = compare_out(&base, &head, &[]);
    assert_eq!(code(&out), 0, "{}", stdout(&out));
}

#[test]
fn allowing_violations_does_not_allow_new_cycles() {
    let (base, head) = base_and_head(RULES);
    // Close a cycle inside the package on top of the violation.
    fs::write(head.path().join("p/a.ts"), "import './b.js';\nexport const a = 1;\n").unwrap();
    let out = compare_out(&base, &head, &["--allow-new-violations"]);
    assert_eq!(code(&out), 1, "{}", stdout(&out));
    assert!(stdout(&out).contains("cycles: 0 → 1"));
}

#[test]
fn the_text_output_lists_the_counts_in_order_and_the_new_violations() {
    // Entries on the head make dead code measured on both sides.
    let (base, head) = base_and_head("packages = [\"/p\"]\nentries = [\"/x.ts\", \"/p/b.ts\"]\n");
    let text = stdout(&compare_out(&base, &head, &[]));
    let line = |needle: &str| text.find(needle).unwrap_or_else(|| panic!("missing {needle:?} in:\n{text}"));
    let cycles = line("files in cycles: 0 → 0\n");
    let boundary = line("boundary violations: 0 → 1\n");
    let new_list = line("new boundary violations:\n  x.ts → p/a.ts (crosses a package boundary)\n");
    let dead = line("unused exports: 0 → 0, unreachable files: 0 → 0\n");
    assert!(cycles < boundary, "{text}");
    assert!(boundary < new_list, "{text}");
    assert!(boundary < dead, "{text}");
}

#[test]
fn only_violations_that_are_new_are_listed() {
    // The base already has the violation x.ts -> p/a.ts; the head adds y.ts -> p/a.ts.
    let base_files = head_files(RULES);
    let mut head_files = base_files.clone();
    head_files.push(("y.ts", "import { a } from './p/a.js';\nexport const y = a;\n"));
    let base = tree(&base_files);
    let head = tree(&head_files);
    let text = stdout(&compare_out(&base, &head, &[]));
    assert!(text.contains("boundary violations: 1 → 2"), "{text}");
    assert!(text.contains("  y.ts → p/a.ts (crosses a package boundary)"), "{text}");
    assert!(!text.contains("  x.ts → p/a.ts"), "{text}");
}

#[test]
fn the_boundary_line_appears_when_only_the_head_has_rules() {
    let base = tree(&[("p/a.ts", "export const a = 1;\n"), ("x.ts", "import { a } from './p/a.js';\nexport const x = a;\n")]);
    let head = tree(&head_files(RULES));
    let text = stdout(&compare_out(&base, &head, &["--allow-new-violations"]));
    // The head's rules measure the base too, and the base already has the violating import.
    assert!(text.contains("boundary violations: 1 → 1"), "{text}");
}

#[test]
fn the_boundary_line_is_absent_when_neither_side_has_rules() {
    let files = [("a.ts", "export const a = 1;\n"), ("b.ts", "import { a } from './a.js';\nexport const b = a;\n")];
    let (base, head) = (tree(&files), tree(&files));
    let text = stdout(&compare_out(&base, &head, &[]));
    assert!(!text.contains("boundary violations"), "{text}");
    assert!(!text.contains("unused exports"), "no entries, no dead-code line: {text}");
}

#[test]
fn growth_of_dead_code_alone_does_not_fail_compare() {
    let config = ("ascore.toml", "entries = [\"/main.ts\"]\n");
    let base = tree(&[config, ("main.ts", "import { a } from './t.js';\nconsole.log(a);\n"), ("t.ts", "export const a = 1;\n")]);
    let head = tree(&[
        config,
        ("main.ts", "import { a } from './t.js';\nconsole.log(a);\n"),
        ("t.ts", "export const a = 1;\nexport const unused = 2;\n"),
    ]);
    let out = compare_out(&base, &head, &[]);
    assert_eq!(code(&out), 0, "{}", stdout(&out));
    assert!(stdout(&out).contains("unused exports: 0 → 1, unreachable files: 0 → 0"), "{}", stdout(&out));
}

#[test]
fn the_json_verdict_has_the_allowance_and_the_new_violations() {
    let (base, head) = base_and_head(RULES);
    let strict: Value = serde_json::from_str(&stdout(&compare_out(&base, &head, &["--json"]))).unwrap();
    assert_eq!(strict["allow_new_violations"], false);
    assert_eq!(strict["passed"], false);
    let listed = strict["new_boundary_violations"].as_array().unwrap();
    assert_eq!(listed.len(), 1);
    let text = listed[0].to_string();
    assert!(text.contains("x.ts") && text.contains("p/a.ts") && text.contains("crosses a package boundary"), "{text}");

    let lenient: Value =
        serde_json::from_str(&stdout(&compare_out(&base, &head, &["--json", "--allow-new-violations"]))).unwrap();
    assert_eq!(lenient["allow_new_violations"], true);
    assert_eq!(lenient["passed"], true);
}

#[test]
fn a_report_of_the_previous_score_version_is_refused_as_another_formula_not_as_unreadable() {
    let dir = tree(&[("a.ts", "export const a = 1;\n"), ("b.ts", "import { a } from './a.js';\nexport const b = a;\n")]);
    let current = report_json(dir.path());

    // Rebuild what version 2 wrote: no new metrics, counts or offender lists.
    let mut old = current.clone();
    old["score_version"] = Value::from(2);
    let metrics = old["metrics"].as_object_mut().unwrap();
    metrics.remove("boundaries");
    metrics.remove("dead_code");
    let counts = old["counts"].as_object_mut().unwrap();
    for key in ["boundary_violations", "unused_exports", "unreachable_files", "exported_names", "entries"] {
        counts.remove(key);
    }
    let offenders = old["offenders"].as_object_mut().unwrap();
    for key in ["boundary_violations", "unused_exports", "unreachable_files"] {
        offenders.remove(key);
    }

    let files = tempfile::tempdir().unwrap();
    let (old_path, new_path) = (files.path().join("old.json"), files.path().join("new.json"));
    fs::write(&old_path, serde_json::to_string(&old).unwrap()).unwrap();
    fs::write(&new_path, serde_json::to_string(&current).unwrap()).unwrap();
    let out = run(&["compare", old_path.to_str().unwrap(), new_path.to_str().unwrap()]);
    let all = format!("{}{}", stdout(&out), String::from_utf8_lossy(&out.stderr));
    assert_ne!(code(&out), 0, "{all}");
    assert!(all.contains("different scoring formulas"), "{all}");
}
