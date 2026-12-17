//! What is scanned and what is not.

mod common;

use ascore::Options;
use common::{code, run, scan, scan_with, stdout, write_tree};

fn app() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    write_tree(
        dir.path(),
        &[
            ("src/a.ts", "import './b.js';\n"),
            ("src/b.ts", "export const b = 1;\n"),
            ("node_modules/pkg/index.js", "module.exports = 1;\n"),
            ("dist/out.js", "console.log(1);\n"),
            ("build/out.js", "console.log(1);\n"),
            ("src/a.test.ts", "import './a.js';\n"),
            ("src/b.spec.ts", "import './b.js';\n"),
            ("src/__tests__/t.ts", "import '../a.js';\n"),
            ("src/types.generated.ts", "export type T = 1;\n"),
            ("src/vendor.min.js", "var a=1;\n"),
            ("src/.hidden/h.ts", "export const h = 1;\n"),
            ("README.md", "# readme\n"),
            ("src/style.css", "a {}\n"),
            ("src/data.json", "{}\n"),
            ("script.rb", "puts 1\n"),
        ],
    );
    dir
}

#[test]
fn default_exclusions_skip_dependencies_build_output_tests_hidden_and_non_js() {
    let dir = app();
    let r = scan(dir.path());
    assert_eq!(r.counts.files, 2, "only src/a.ts and src/b.ts are scanned");
    assert_eq!(r.counts.edges, 1);
}

#[test]
fn include_tests_adds_test_files_and_directories() {
    let dir = app();
    let options = Options { include_tests: true, ..Options::default() };
    // a.ts, b.ts, a.test.ts, b.spec.ts, __tests__/t.ts
    assert_eq!(scan_with(dir.path(), &options).counts.files, 5);
    let out = run(&[dir.path().to_str().unwrap(), "--include-tests", "--json"]);
    let v: serde_json::Value = serde_json::from_str(&stdout(&out)).unwrap();
    assert_eq!(v["counts"]["files"], 5);
}

#[test]
fn no_default_excludes_scans_everything_but_hidden_and_gitignored() {
    let dir = app();
    let options = Options { no_default_excludes: true, ..Options::default() };
    // a, b, node_modules/pkg/index, dist/out, build/out, a.test, b.spec, t,
    // types.generated, vendor.min — .hidden/h.ts stays out.
    assert_eq!(scan_with(dir.path(), &options).counts.files, 10);
}

#[test]
fn exclude_option_patterns() {
    let dir = app();
    write_tree(dir.path(), &[("src/legacy/old.ts", "import '../a.js';\n"), ("docs/d.ts", "export {};\n")]);
    assert_eq!(scan(dir.path()).counts.files, 4);
    let options = Options { exclude: vec!["legacy".into(), "docs/**".into()], ..Options::default() };
    assert_eq!(scan_with(dir.path(), &options).counts.files, 2);
    let out = run(&[dir.path().to_str().unwrap(), "--exclude", "legacy", "--exclude", "docs", "--json"]);
    let v: serde_json::Value = serde_json::from_str(&stdout(&out)).unwrap();
    assert_eq!(v["counts"]["files"], 2);
}

#[test]
fn ascore_toml_exclude_and_command_line_add_up() {
    let dir = app();
    write_tree(
        dir.path(),
        &[
            ("src/legacy/old.ts", "import '../a.js';\n"),
            ("docs/d.ts", "export {};\n"),
            ("ascore.toml", "exclude = [\"docs\"]\n"),
        ],
    );
    assert_eq!(scan(dir.path()).counts.files, 3);
    let options = Options { exclude: vec!["legacy".into()], ..Options::default() };
    assert_eq!(scan_with(dir.path(), &options).counts.files, 2);
}

#[test]
fn ascore_toml_include_tests_and_default_excludes() {
    let dir = app();
    write_tree(dir.path(), &[("ascore.toml", "include_tests = true\n")]);
    assert_eq!(scan(dir.path()).counts.files, 5);
    write_tree(dir.path(), &[("ascore.toml", "default_excludes = false\n")]);
    assert_eq!(scan(dir.path()).counts.files, 10);
}

#[test]
fn a_gitignore_inside_the_tree_applies_without_a_git_repository() {
    let dir = app();
    write_tree(
        dir.path(),
        &[
            (".gitignore", "secret/\n*.tmp.ts\n"),
            ("src/secret/s.ts", "export {};\n"),
            ("src/x.tmp.ts", "export {};\n"),
        ],
    );
    assert!(!dir.path().join(".git").exists());
    assert_eq!(scan(dir.path()).counts.files, 2);
}

#[test]
fn an_empty_scan_is_not_measured_and_exits_zero() {
    let dir = tempfile::tempdir().unwrap();
    write_tree(dir.path(), &[("README.md", "x\n")]);
    let out = run(&[dir.path().to_str().unwrap()]);
    assert_eq!(code(&out), 0);
    assert_eq!(stdout(&out), "not measured\n");
}

#[test]
fn all_source_extensions_are_scanned() {
    let dir = tempfile::tempdir().unwrap();
    let names = ["a.ts", "b.tsx", "c.mts", "d.cts", "e.js", "f.jsx", "g.mjs", "h.cjs"];
    let files: Vec<(&str, &str)> = names.iter().map(|n| (*n, "export const x = 1;\n")).collect();
    write_tree(dir.path(), &files);
    assert_eq!(scan(dir.path()).counts.files, 8);
}

fn exclude_tree() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    write_tree(
        dir.path(),
        &[
            ("main.ts", "import './docs/a.js';\n"),
            ("docs/a.ts", "export const a = 1;\n"),
            ("src/docs/b.ts", "export const b = 1;\n"),
            ("src/docs.ts", "export const d = 1;\n"),
            ("legacy/x.js", "export const x = 1;\n"),
            ("legacy/deep/y.js", "export const y = 1;\n"),
            ("legacy/deep/z.ts", "export const z = 1;\n"),
        ],
    );
    dir
}

fn files_with(exclude: &str) -> u64 {
    let dir = exclude_tree();
    let options = Options { exclude: vec![exclude.into()], ..Options::default() };
    scan_with(dir.path(), &options).counts.files
}

#[test]
fn exclude_without_slash_matches_any_depth() {
    // 7 files; `docs` removes the folders docs/ and src/docs/ (src/docs.ts is not named `docs`).
    assert_eq!(files_with("docs"), 5);
}

#[test]
fn exclude_with_leading_slash_matches_only_the_root() {
    // Only the root docs/a.ts goes (src/docs.ts and src/docs/b.ts stay).
    assert_eq!(files_with("/docs"), 6);
}

#[test]
fn exclude_glob_matches_only_the_matching_files() {
    // legacy/x.js is not under a sub-folder, `**` also matches zero folders;
    // legacy/deep/z.ts is not JavaScript and stays.
    assert_eq!(files_with("legacy/**/*.js"), 5);
}

#[test]
fn files_of_other_languages_are_neither_counted_nor_scored() {
    let plain = tempfile::tempdir().unwrap();
    let mixed = tempfile::tempdir().unwrap();
    let ts: &[(&str, &str)] = &[
        ("src/a.ts", "import './b.js';\nimport '../lib/c.js';\n"),
        ("src/b.ts", "export const b = 1;\n"),
        ("lib/c.ts", "export const c = 1;\n"),
    ];
    write_tree(plain.path(), ts);
    write_tree(mixed.path(), ts);
    write_tree(
        mixed.path(),
        &[
            ("tools/run.rb", "require 'os'\n"),
            ("cmd/main.go", "package main\nimport \"fmt\"\n"),
            ("native/lib.zig", "const std = @import(\"std\");\n"),
            ("src/App.vue", "<script>import './b.js'</script>\n"),
            ("data.json", "{}\n"),
            ("src/style.css", "@import './x.css';\n"),
        ],
    );
    let (p, m) = (scan(plain.path()), scan(mixed.path()));
    assert_eq!(m.counts.files, 3);
    assert_eq!(m.score, p.score);
    assert_eq!(m.counts.directories, p.counts.directories);
    assert_eq!(m.counts.edges, p.counts.edges);
}
