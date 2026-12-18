//! The same tree gives the same bytes, wherever it lives.

mod common;

use common::{code, copy_dir, fixture, run, stdout, tree};

fn json(path: &std::path::Path) -> String {
    let out = run(&[path.to_str().unwrap(), "--json"]);
    assert_eq!(code(&out), 0);
    stdout(&out)
}

#[test]
fn two_scans_of_one_tree_are_byte_identical() {
    let golden = fixture("golden");
    let first = json(&golden);
    for _ in 0..5 {
        assert_eq!(json(&golden), first);
    }
}

#[test]
fn copies_at_different_paths_are_byte_identical() {
    let one = tempfile::tempdir().unwrap();
    let two = tempfile::tempdir().unwrap();
    let nested = two.path().join("some").join("deeper").join("place");
    copy_dir(&fixture("golden"), &one.path().join("golden-copy"));
    copy_dir(&fixture("golden"), &nested);
    let a = json(&one.path().join("golden-copy"));
    let b = json(&nested);
    assert_eq!(a, b);
    assert_eq!(a, json(&fixture("golden")));
    assert!(!a.contains(one.path().to_str().unwrap()));
}

#[test]
fn a_tree_with_rules_and_dead_code_gives_the_same_bytes_every_time() {
    let dir = tree(&[
        ("ascore.toml", "packages = [\"/p\"]\nentries = [\"/main.ts\"]\n\n[[layers]]\nname = \"low\"\npaths = [\"/p/low\"]\n\n[[layers]]\nname = \"high\"\npaths = [\"/p/high\"]\n"),
        ("main.ts", "import { h } from './p/high/h.js';\nconsole.log(h);\n"),
        ("p/high/h.ts", "import { l } from '../low/l.js';\nexport const h = l;\nexport const unusedH = 1;\n"),
        ("p/low/l.ts", "import { h } from '../high/h.js';\nexport const l = 1;\nexport const unusedL = h;\n"),
        ("outside.ts", "import { l } from './p/low/l.js';\nexport const o = l;\n"),
        ("island1.ts", "import './island2.js';\nexport const i1 = 1;\n"),
        ("island2.ts", "import './island1.js';\nexport const i2 = 1;\n"),
    ]);
    let first = json(dir.path());
    let parsed: serde_json::Value = serde_json::from_str(&first).unwrap();
    // The tree really exercises every list, so that equal bytes mean something.
    assert!(parsed["counts"]["boundary_violations"].as_u64().unwrap() >= 2);
    assert!(parsed["counts"]["unused_exports"].as_u64().unwrap() >= 2);
    assert!(parsed["counts"]["unreachable_files"].as_u64().unwrap() >= 2);
    for _ in 0..5 {
        assert_eq!(json(dir.path()), first);
    }
}

#[test]
fn go_fixture_gives_the_same_bytes_every_time_and_at_any_path() {
    let go = fixture("go-golden");
    let first = json(&go);
    for _ in 0..5 {
        assert_eq!(json(&go), first);
    }
    let copy = tempfile::tempdir().unwrap();
    let nested = copy.path().join("some").join("deeper").join("place");
    copy_dir(&go, &nested);
    assert_eq!(json(&nested), first);
}

#[test]
fn python_fixture_gives_the_same_bytes_every_time_and_at_any_path() {
    let python = fixture("python-golden");
    let first = json(&python);
    for _ in 0..5 {
        assert_eq!(json(&python), first);
    }
    let copy = tempfile::tempdir().unwrap();
    let nested = copy.path().join("some").join("deeper").join("place");
    copy_dir(&python, &nested);
    assert_eq!(json(&nested), first);
}
