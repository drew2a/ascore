//! The same tree gives the same bytes, wherever it lives.

mod common;

use common::{code, copy_dir, fixture, run, stdout};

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
