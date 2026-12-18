//! The default exclusions of one language must not hide the code of another.

mod common;

use ascore::config::{DEFAULT_EXCLUDES, TEST_EXCLUDES};
use ascore::lang::languages;
use common::{report_json, tree};

/// Patterns that apply to the files of every language. A name belongs here
/// only when no language would give it to a package of real code.
const SAFE_EVERYWHERE: &[&str] = &[
    // Third-party and generated code.
    "vendor", "node_modules", "bower_components", "site-packages", "venv", "__pycache__", "__generated__",
    "*.generated.*", "*.gen.*",
    // Tests.
    "test", "tests", "e2e", "fixtures", "__tests__", "__mocks__", "__fixtures__", "__snapshots__",
    "*.test.*", "*.spec.*", "*.e2e.*", "*.stories.*",
];

#[test]
fn a_pattern_for_all_files_names_its_languages_extension_or_is_agreed_to_be_safe() {
    for pattern in DEFAULT_EXCLUDES.iter().chain(TEST_EXCLUDES) {
        assert!(SAFE_EVERYWHERE.contains(pattern), "{pattern}");
    }
    for language in languages() {
        for pattern in language.default_excludes().iter().chain(language.test_excludes()) {
            let own_extension =
                pattern.rsplit_once('.').is_some_and(|(_, extension)| language.extensions().contains(&extension));
            assert!(own_extension || SAFE_EVERYWHERE.contains(pattern), "{}: {pattern}", language.name());
        }
    }
}

#[test]
fn python_packages_named_like_javascript_output_are_scanned() {
    let names = ["build", "dist", "out", "coverage", "playwright", "cypress"];
    let files: Vec<(String, &str)> = names
        .iter()
        .flat_map(|name| [(format!("{name}/a.py"), "from . import b\n"), (format!("{name}/b.py"), "x = 1\n")])
        .collect();
    let dir = tree(&files.iter().map(|(path, text)| (path.as_str(), *text)).collect::<Vec<_>>());
    let counts = &report_json(dir.path())["counts"];
    assert_eq!(counts["files"], 12);
    assert_eq!(counts["edges"], 6);
}

#[test]
fn the_same_directories_stay_hidden_for_javascript_and_its_manifests() {
    let dir = tree(&[
        ("src/a.ts", "import 'lib';\n"),
        ("build/b.js", "1;\n"),
        ("dist/package.json", "{\"name\": \"lib\", \"main\": \"../src/c.ts\"}\n"),
        ("src/c.ts", "export const c = 1;\n"),
        ("playwright/d.ts", "1;\n"),
        ("playwright/package.json", "{\"name\": \"lib\", \"main\": \"../src/c.ts\"}\n"),
    ]);
    let counts = &report_json(dir.path())["counts"];
    assert_eq!(counts["files"], 2);
    assert_eq!(counts["edges"], 0);
}

#[test]
fn copies_that_setuptools_writes_are_not_scanned() {
    let dir = tree(&[("p/a.py", "x = 1\n"), ("sub/build/lib/p/a.py", "x = 1\n"), ("build/lib.linux-x86_64/p/a.py", "x = 1\n")]);
    assert_eq!(report_json(dir.path())["counts"]["files"], 1);
}

#[test]
fn a_module_called_like_a_setuptools_directory_is_scanned() {
    let dir = tree(&[("build/main.py", "from . import lib\n"), ("build/lib.py", "x = 1\n")]);
    assert_eq!(report_json(dir.path())["counts"]["edges"], 1);
}

#[cfg(unix)]
#[test]
fn a_link_in_build_output_does_not_lead_an_import() {
    let dir = tree(&[("core/m.py", ""), ("main.py", "import build.lib.core.m\n"), ("build/lib/README", "")]);
    std::os::unix::fs::symlink("../../core", dir.path().join("build/lib/core")).unwrap();
    assert_eq!(report_json(dir.path())["counts"]["edges"], 0);
}

#[test]
fn underscore_names_are_hidden_for_go_only() {
    let dir = tree(&[
        ("go.mod", "module m\n"),
        ("a.go", "package a\n"),
        ("_old.go", "package a\n"),
        ("pkg/__init__.py", "x = 1\n"),
        ("pkg/_private.py", "x = 1\n"),
        ("_lib/m.ts", "export const m = 1;\n"),
    ]);
    assert_eq!(report_json(dir.path())["counts"]["files"], 4);
}
