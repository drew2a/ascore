//! The command-line interface of the binary.

mod common;

use std::fs;

use common::{code, copy_dir, fixture, run, scan, stdout, write_tree};

#[test]
fn prints_one_line_with_the_integer() {
    let out = run(&[fixture("layered").to_str().unwrap()]);
    assert_eq!(code(&out), 0);
    assert_eq!(stdout(&out), "6174\n");
}

#[test]
fn defaults_to_the_current_directory() {
    let out = common::run_in(&fixture("layered"), &[]);
    assert_eq!(code(&out), 0);
    assert_eq!(stdout(&out), "6174\n");
}

#[test]
fn json_output_is_valid_and_carries_the_same_score() {
    let out = run(&[fixture("golden").to_str().unwrap(), "--json"]);
    assert_eq!(code(&out), 0);
    let value: serde_json::Value = serde_json::from_str(&stdout(&out)).unwrap();
    let plain = run(&[fixture("golden").to_str().unwrap()]);
    assert_eq!(value["score"].as_u64().unwrap().to_string(), stdout(&plain).trim());
    assert!(value["metrics"]["acyclicity"]["score"].is_number());
    assert!(value["counts"]["files"].is_number());
    assert!(value["offenders"]["cycles"].is_array());
    assert!(value["score_version"].is_number());
}

#[test]
fn the_version_is_0_10_0_and_the_score_version_is_10() {
    let out = run(&["--version"]);
    assert_eq!(code(&out), 0);
    assert_eq!(stdout(&out), "ascore 0.10.0\n");
    let report = common::report_json(&fixture("layered"));
    assert_eq!(report["ascore"], "0.10.0");
    assert_eq!(report["score_version"], 10);
}

#[test]
fn missing_directory_exits_with_two() {
    let out = run(&["/nonexistent/ascore-test-dir"]);
    assert_eq!(code(&out), 2);
    assert!(stdout(&out).is_empty());
}

/// The layered fixture, plus an optional extra file.
fn layered_copy(extra: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    copy_dir(&fixture("layered"), dir.path());
    write_tree(dir.path(), extra);
    dir
}

/// The layered app where one file imports many others: a score drop with no new cycle.
fn degraded() -> tempfile::TempDir {
    let mut files: Vec<(String, String)> = Vec::new();
    let mut hub = String::new();
    for i in 0..30 {
        files.push((format!("src/domain/extra{i:02}.ts"), "export const x = 1;\n".to_string()));
        hub.push_str(&format!("import '../domain/extra{i:02}.js';\n"));
    }
    files.push(("src/ui/hub.ts".into(), hub));
    let refs: Vec<(&str, &str)> = files.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    layered_copy(&refs)
}

fn drop_between(base: &std::path::Path, head: &std::path::Path) -> i64 {
    i64::from(scan(base).score.unwrap()) - i64::from(scan(head).score.unwrap())
}

fn compare_args<'a>(base: &'a str, head: &'a str, extra: &[&'a str]) -> Vec<&'a str> {
    let mut args = vec!["compare", base, head];
    args.extend_from_slice(extra);
    args
}

#[test]
fn compare_equal_trees_passes() {
    let base = fixture("layered");
    let b = base.to_str().unwrap();
    let out = run(&compare_args(b, b, &[]));
    assert_eq!(code(&out), 0);
    let text = stdout(&out);
    assert!(text.starts_with("score: 6174 → 6174 (+0, margin 25)\n"), "{text}");
    assert!(text.contains("cycles: 0 → 0"));
    assert!(!text.contains("unused exports"), "no entries, no dead-code line: {text}");
    assert!(!text.contains("boundary violations"), "no rules, no boundary line: {text}");
    assert!(text.trim_end().ends_with("ok"));
}

#[test]
fn compare_fails_when_head_drops_more_than_the_margin() {
    let head = degraded();
    let base = fixture("layered");
    let drop = drop_between(&base, head.path());
    assert!(drop > 25, "precondition: the degraded tree must drop by more than 25, got {drop}");
    assert_eq!(scan(head.path()).counts.cycles, 0);
    let (b, h) = (base.to_str().unwrap(), head.path().to_str().unwrap());
    let out = run(&compare_args(b, h, &[]));
    assert_eq!(code(&out), 1);
    assert!(stdout(&out).contains("FAIL"));
    assert!(stdout(&out).contains("margin 25"));
}

#[test]
fn compare_respects_the_margin_option() {
    let head = degraded();
    let base = fixture("layered");
    let drop = drop_between(&base, head.path());
    let (b, h) = (base.to_str().unwrap(), head.path().to_str().unwrap());
    // A drop equal to the margin is fine; one point less margin fails.
    let at = drop.to_string();
    let below = (drop - 1).to_string();
    assert_eq!(code(&run(&compare_args(b, h, &["--margin", &at]))), 0);
    assert_eq!(code(&run(&compare_args(b, h, &["--margin", &below]))), 1);
}

#[test]
fn compare_fails_on_new_cycles_even_within_the_margin() {
    // product imports catalog-service, which imports product: one new cycle.
    let head = layered_copy(&[(
        "src/domain/product.ts",
        "import { listProducts } from '../services/catalog-service.js';\nexport class Product {\n  constructor(public id: number) {}\n  all() { return listProducts(); }\n}\n",
    )]);
    let base = fixture("layered");
    assert_eq!(scan(head.path()).counts.cycles, 1);
    let (b, h) = (base.to_str().unwrap(), head.path().to_str().unwrap());
    let out = run(&compare_args(b, h, &["--margin", "10000"]));
    assert_eq!(code(&out), 1, "{}", stdout(&out));
    assert!(stdout(&out).contains("cycles: 0 → 1"));
    assert!(stdout(&out).contains("files new in a cycle"));

    let out = run(&compare_args(b, h, &["--margin", "10000", "--allow-new-cycles"]));
    assert_eq!(code(&out), 0, "{}", stdout(&out));
}

#[test]
fn compare_accepts_two_json_reports() {
    let head = degraded();
    let base = fixture("layered");
    let dir = tempfile::tempdir().unwrap();
    let base_json = dir.path().join("base.json");
    let head_json = dir.path().join("head.json");
    fs::write(&base_json, stdout(&run(&[base.to_str().unwrap(), "--json"]))).unwrap();
    fs::write(&head_json, stdout(&run(&[head.path().to_str().unwrap(), "--json"]))).unwrap();
    let (b, h) = (base_json.to_str().unwrap(), head_json.to_str().unwrap());
    let out = run(&compare_args(b, h, &[]));
    assert_eq!(code(&out), 1);
    assert!(stdout(&out).starts_with("score: 6174 → "));
    let out = run(&compare_args(b, h, &["--margin", "10000"]));
    assert_eq!(code(&out), 0);
    let same = run(&compare_args(b, b, &[]));
    assert_eq!(code(&same), 0);
}

#[test]
fn compare_takes_the_default_margin_from_the_heads_ascore_toml() {
    let head = degraded();
    let base = fixture("layered");
    let (b, h) = (base.to_str().unwrap(), head.path().to_str().unwrap());
    assert_eq!(code(&run(&compare_args(b, h, &[]))), 1);
    fs::write(head.path().join("ascore.toml"), "[compare]\nmargin = 10000\n").unwrap();
    let out = run(&compare_args(b, h, &[]));
    assert_eq!(code(&out), 0, "{}", stdout(&out));
    assert!(stdout(&out).contains("margin 10000"));
    // The command line wins over the file.
    let out = run(&compare_args(b, h, &["--margin", "1"]));
    assert_eq!(code(&out), 1);
}

#[test]
fn compare_allow_new_cycles_comes_from_the_heads_ascore_toml() {
    let head = layered_copy(&[
        (
            "src/domain/product.ts",
            "import { listProducts } from '../services/catalog-service.js';\nexport class Product {\n  constructor(public id: number) {}\n  all() { return listProducts(); }\n}\n",
        ),
        ("ascore.toml", "[compare]\nmargin = 10000\nallow_new_cycles = true\n"),
    ]);
    let base = fixture("layered");
    let out = run(&compare_args(base.to_str().unwrap(), head.path().to_str().unwrap(), &[]));
    assert_eq!(code(&out), 0, "{}", stdout(&out));
}

/// Five files, one import between two of them: fewer than half are connected.
fn mostly_unconnected() -> tempfile::TempDir {
    common::tree(&[
        ("a.ts", "import './b';\n"),
        ("b.ts", "export const b = 1;\n"),
        ("c.ts", "export const c = 1;\n"),
        ("d.ts", "export const d = 1;\n"),
        ("e.ts", "export const e = 1;\n"),
    ])
}

#[test]
fn a_mostly_unconnected_tree_is_not_measured() {
    let dir = mostly_unconnected();
    let out = run(&[dir.path().to_str().unwrap()]);
    assert_eq!(code(&out), 0);
    assert_eq!(stdout(&out), "not measured\n");
    assert!(String::from_utf8_lossy(&out.stderr).contains("2 of 5"));
    let json = common::report_json(dir.path());
    assert!(json["score"].is_null());
    assert_eq!(json["counts"]["connected_files"], 2);
}

#[test]
fn a_tree_that_is_not_measured_names_the_folders_of_its_unconnected_files() {
    let dir = common::tree(&[
        ("shop/views.py", "import shop.models\nimport users.models\n"),
        ("shop/models.py", "B = 1\n"),
        ("users/models.py", "B = 1\n"),
        ("shop/migrations/0001_initial.py", "A = 1\n"),
        ("shop/migrations/0002_more.py", "A = 2\n"),
        ("users/migrations/0001_initial.py", "A = 1\n"),
        ("data/sample.py", "A = 1\n"),
        ("data/deep/other.py", "A = 1\n"),
    ]);
    let out = run(&[dir.path().to_str().unwrap()]);
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(said.contains("are in: **/migrations/ (3), /data/ (2). If a folder holds no source"), "{said}");
}

#[test]
fn a_tree_of_scripts_side_by_side_gets_no_folders_named() {
    let dir = common::tree(&[
        ("a.py", "A = 1\n"),
        ("b.py", "A = 1\n"),
        ("c.py", "A = 1\n"),
        ("d.py", "A = 1\n"),
        ("old/e.py", "A = 1\n"),
    ]);
    let said = String::from_utf8_lossy(&run(&[dir.path().to_str().unwrap()]).stderr).into_owned();
    assert!(said.contains("not measured") && !said.contains("--exclude"), "{said}");
}

#[test]
fn a_name_shared_with_a_connected_folder_is_not_made_a_pattern() {
    let dir = common::tree(&[
        ("p1/util/a.py", "A = 1\n"),
        ("p1/util/b.py", "A = 1\n"),
        ("p1/util/c.py", "A = 1\n"),
        ("p2/util/a.py", "A = 1\n"),
        ("p2/util/b.py", "A = 1\n"),
        ("p3/main.py", "import p3.util.a\nimport p3.util.b\n"),
        ("p3/util/a.py", "A = 1\n"),
        ("p3/util/b.py", "A = 1\n"),
    ]);
    let said = String::from_utf8_lossy(&run(&[dir.path().to_str().unwrap()]).stderr).into_owned();
    assert!(said.contains("are in: /p1/util/ (3), /p2/util/ (2). If"), "{said}");
}

#[test]
fn compare_with_an_unmeasured_base_skips_the_score_rule() {
    let base = mostly_unconnected();
    let head = fixture("layered");
    let out = run(&compare_args(base.path().to_str().unwrap(), head.to_str().unwrap(), &[]));
    assert_eq!(code(&out), 0, "{}", stdout(&out));
    assert!(stdout(&out).starts_with("score: not measured → 6174\n"), "{}", stdout(&out));
}
