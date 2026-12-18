//! How Go imports are read and how they become edges.

mod common;

use std::path::Path;

use ascore::lang::go::Go;
use ascore::lang::{Language, SourceFile};
use ascore::resolve::build_graph;
use ascore::scan::{parse_all, walk_tree};
use ascore::Options;
use common::tree;

fn read(text: &str) -> SourceFile {
    Go.parse(Path::new("a.go"), text)
}

/// The edges as `"from -> to"` lines, then the external and the missing imports.
fn resolve(files: &[(&str, &str)]) -> (Vec<String>, u64, u64) {
    let dir = tree(files);
    let tree = walk_tree(dir.path(), &Options::default()).unwrap();
    let parsed = parse_all(&tree);
    let (graph, counts, _) = build_graph(&tree, &parsed, None);
    let path = |file: &u32| graph.paths[*file as usize].as_str();
    let edges = graph.edges.iter().map(|(from, to, _)| format!("{} -> {}", path(from), path(to))).collect();
    (edges, counts.external, counts.unresolved_relative)
}

fn edges(files: &[(&str, &str)]) -> Vec<String> {
    resolve(files).0
}

#[test]
fn every_form_of_import_is_read() {
    let file = read(
        "package a\n\nimport \"fmt\"\nimport (\n\t\"os\"\n\tb \"example.com/m/b\"\n\t. \"example.com/m/c\"\n\t_ \"example.com/m/d\"\n\t`example.com/m/e`\n)\n",
    );
    let specifiers: Vec<_> = file.imports.iter().map(|import| import.specifier.as_str()).collect();
    assert_eq!(specifiers, ["fmt", "os", "example.com/m/b", "example.com/m/c", "example.com/m/d", "example.com/m/e"]);
    assert!(file.imports.iter().all(|import| import.whole));
    assert_eq!(file.imports[0].lines, [3]);
    assert_eq!(file.imports[1].lines, [5]);
    assert_eq!(file.declares, ["a"]);
}

#[test]
fn a_single_module_resolves_its_own_prefix() {
    let found = edges(&[
        ("go.mod", "module example.com/m\n\ngo 1.22\n"),
        ("main.go", "package main\nimport \"example.com/m/util\"\n"),
        ("util/util.go", "package util\n"),
    ]);
    assert_eq!(found, ["*.go -> util/*.go"]);
}

#[test]
fn an_import_of_the_module_itself_leads_to_its_root() {
    let found = edges(&[
        ("go.mod", "module example.com/m\n"),
        ("cmd/main.go", "package main\nimport \"example.com/m\"\n"),
        ("m.go", "package m\n"),
    ]);
    assert_eq!(found, ["cmd/*.go -> *.go"]);
}

#[test]
fn an_import_of_a_package_of_three_files_is_one_edge_between_two_packages() {
    let dir = tree(&[
        ("go.mod", "module m\n"),
        ("a/one.go", "package a\nimport \"m/b\"\n"),
        ("a/two.go", "package a\nimport \"m/b\"\n"),
        ("b/x.go", "package b\n"),
        ("b/y.go", "package b\n"),
        ("b/z.go", "package b\n"),
    ]);
    let tree = walk_tree(dir.path(), &Options::default()).unwrap();
    let parsed = parse_all(&tree);
    let (graph, _, _) = build_graph(&tree, &parsed, None);
    assert_eq!(graph.paths, ["a/*.go", "b/*.go"]);
    assert_eq!(graph.edges.len(), 1);
    let report = common::scan(dir.path());
    assert_eq!(report.counts.files, 2);
    assert_eq!(report.counts.source_files, 5);
}

#[test]
fn a_generator_beside_a_package_stays_a_node_and_the_package_holds_the_rest() {
    let dir = tree(&[
        ("go.mod", "module m\n"),
        ("app/app.go", "package app\nimport \"m/lib\"\n"),
        ("lib/a.go", "package lib\nfunc A() {}\n"),
        ("lib/b.go", "package lib\nfunc B() {}\n"),
        ("lib/gen.go", "//go:build ignore\n\npackage main\nfunc Generate() {}\n"),
    ]);
    let tree = walk_tree(dir.path(), &Options::default()).unwrap();
    let parsed = parse_all(&tree);
    let (graph, _, _) = build_graph(&tree, &parsed, None);
    assert_eq!(graph.paths, ["app/*.go", "lib/*.go", "lib/gen.go"]);
    let package = parsed.iter().find(|file| file.path == "lib/*.go").unwrap();
    assert_eq!(package.export_names, ["A", "B"]);
    let found: Vec<_> = graph.edges.iter().map(|(from, to, _)| (*from, *to)).collect();
    assert_eq!(found, [(0, 1)]);
}

#[test]
fn nested_modules_resolve_by_the_longest_module_path() {
    let found = edges(&[
        ("go.mod", "module example.com/m\n"),
        ("a.go", "package m\nimport \"example.com/m/sub/x\"\n"),
        ("sub/go.mod", "module example.com/m/sub\n"),
        ("sub/x/x.go", "package x\nimport \"example.com/m/sub/y\"\n"),
        ("sub/y/y.go", "package y\n"),
        ("x/x.go", "package x\n"),
    ]);
    assert_eq!(found, ["*.go -> sub/x/*.go", "sub/x/*.go -> sub/y/*.go"]);
}

#[test]
fn modules_of_a_workspace_import_each_others_packages() {
    let found = edges(&[
        ("go.work", "go 1.22\nuse (\n\t./one\n\t./two\n)\n"),
        ("one/go.mod", "module example.com/one\n"),
        ("one/one.go", "package one\nimport \"example.com/two/b\"\n"),
        ("two/go.mod", "module example.com/two\n"),
        ("two/b/b.go", "package b\nimport \"example.com/one\"\n"),
    ]);
    assert_eq!(found, ["one/*.go -> two/b/*.go", "two/b/*.go -> one/*.go"]);
}

#[test]
fn a_replace_to_a_directory_of_the_tree_is_followed() {
    let found = edges(&[
        (
            "app/go.mod",
            "module example.com/app\n\nrequire example.com/lib v1.0.0\n\nreplace example.com/lib v1.0.0 => ../lib // local\n",
        ),
        ("app/main.go", "package main\nimport \"example.com/lib/deep\"\n"),
        ("lib/deep/d.go", "package deep\n"),
    ]);
    assert_eq!(found, ["app/*.go -> lib/deep/*.go"]);
    let block = edges(&[
        ("go.mod", "module m\nreplace (\n\texample.com/lib => ./third_party/lib\n\texample.com/far => github.com/x/far v1.0.0\n)\n"),
        ("main.go", "package main\nimport (\n\t\"example.com/lib\"\n\t\"example.com/far\"\n)\n"),
        ("third_party/lib/l.go", "package lib\n"),
    ]);
    assert_eq!(block, ["*.go -> third_party/lib/*.go"]);
}

#[test]
fn an_import_of_a_directory_without_go_files_is_missing() {
    let (found, external, missing) = resolve(&[
        ("go.mod", "module m\n"),
        ("main.go", "package main\nimport _ \"m/docs\"\nimport \"m/gone\"\n"),
        ("docs/readme.md", "text\n"),
    ]);
    assert!(found.is_empty());
    assert_eq!((external, missing), (1, 1));
}

#[test]
fn the_standard_library_and_foreign_modules_are_external() {
    let (found, external, missing) = resolve(&[
        ("go.mod", "module m\n"),
        ("main.go", "package main\nimport (\n\t\"fmt\"\n\t\"github.com/other/lib\"\n)\n"),
    ]);
    assert!(found.is_empty());
    assert_eq!((external, missing), (2, 0));
}

#[test]
fn without_a_go_mod_every_import_is_external() {
    let (found, external, _) = resolve(&[
        ("main.go", "package main\nimport \"m/util\"\n"),
        ("util/util.go", "package util\n"),
    ]);
    assert!(found.is_empty());
    assert_eq!(external, 1);
}

#[test]
fn a_vendor_mod_is_read_like_a_go_mod_and_loses_to_a_go_mod() {
    let found = edges(&[
        ("vendor.mod", "module example.com/m\n"),
        ("main.go", "package main\nimport \"example.com/m/util\"\n"),
        ("util/util.go", "package util\n"),
    ]);
    assert_eq!(found, ["*.go -> util/*.go"]);
    let both = edges(&[
        ("go.mod", "module example.com/real\n"),
        ("vendor.mod", "module example.com/other\n"),
        ("main.go", "package main\nimport \"example.com/other/util\"\n"),
        ("util/util.go", "package util\n"),
    ]);
    assert!(both.is_empty());
}

const THREE_IMPORTS: &str = "package main\nimport (\n\t\"github.com/acme/app/pkg/x\"\n\t\"github.com/acme/app/pkg/y\"\n\t\"github.com/acme/app/pkg/x\"\n)\n";

#[test]
fn without_a_module_the_root_path_is_inferred_from_the_imports() {
    let found = edges(&[
        ("main.go", THREE_IMPORTS),
        ("pkg/x/x.go", "package x\n"),
        ("pkg/y/y.go", "package y\n"),
    ]);
    assert_eq!(found, ["*.go -> pkg/x/*.go", "*.go -> pkg/y/*.go"]);
}

#[test]
fn a_foreign_import_that_ends_like_a_local_directory_loses_the_vote() {
    let found = edges(&[
        ("main.go", THREE_IMPORTS),
        ("other.go", "package main\nimport \"github.com/other/lib/util\"\n"),
        ("pkg/x/x.go", "package x\n"),
        ("pkg/y/y.go", "package y\n"),
        ("util/util.go", "package util\n"),
    ]);
    assert_eq!(found, ["*.go -> pkg/x/*.go", "*.go -> pkg/y/*.go"]);
}

#[test]
fn fewer_than_three_votes_infer_nothing() {
    let (found, external, _) = resolve(&[
        ("main.go", "package main\nimport (\n\t\"github.com/acme/app/pkg/x\"\n\t\"github.com/acme/app/pkg/y\"\n)\n"),
        ("pkg/x/x.go", "package x\n"),
        ("pkg/y/y.go", "package y\n"),
    ]);
    assert!(found.is_empty());
    assert_eq!(external, 2);
}

#[test]
fn a_tree_with_a_go_mod_infers_nothing_from_its_imports() {
    let found = edges(&[
        ("go.mod", "module example.com/m\n"),
        ("main.go", THREE_IMPORTS),
        ("pkg/x/x.go", "package x\n"),
        ("pkg/y/y.go", "package y\n"),
    ]);
    assert!(found.is_empty());
}

#[test]
fn a_test_package_beside_the_real_one_is_not_the_target() {
    let dir = tree(&[
        ("go.mod", "module m\n"),
        ("main.go", "package main\nimport \"m/lib\"\n"),
        ("lib/a_test.go", "package lib_test\n"),
        ("lib/a.go", "package lib\n"),
        ("lib/b.go", "package lib\n"),
    ]);
    let options = Options { include_tests: true, ..Options::default() };
    let tree = walk_tree(dir.path(), &options).unwrap();
    let parsed = parse_all(&tree);
    let (graph, _, _) = build_graph(&tree, &parsed, None);
    let paths: Vec<_> = graph.edges.iter().map(|(_, to, _)| graph.paths[*to as usize].as_str()).collect();
    assert_eq!(paths, ["lib/*.go"]);
}

#[test]
fn import_c_is_external() {
    let (found, external, _) = resolve(&[
        ("go.mod", "module C\n"),
        ("main.go", "package main\n\n// #include <stdio.h>\nimport \"C\"\n"),
        ("c.go", "package c\n"),
    ]);
    assert!(found.is_empty());
    assert_eq!(external, 1);
}

#[test]
fn exports_and_abstract_exports_of_one_file() {
    let file = read(
        "package a\n\
         type Reader interface{ Read() }\n\
         type Alias = interface{}\n\
         type Plain struct{}\n\
         type hidden interface{}\n\
         func Open() {}\n\
         func (p Plain) Method() {}\n\
         func local() {}\n\
         const (\n\tMax = 1\n\tmin = 0\n)\n\
         var A, b = 1, 2\n\
         var (\n\tZ int\n)\n",
    );
    assert_eq!(file.export_names, ["A", "Alias", "Max", "Open", "Plain", "Reader", "Z"]);
    assert_eq!(file.exports, 7);
    assert_eq!(file.abstract_exports, 2);
}

#[test]
fn a_file_with_a_syntax_error_still_gives_what_parsed() {
    let file = read("package a\nimport \"fmt\"\nfunc Broken( {\ntype T struct{}\n");
    assert_eq!(file.imports.len(), 1);
    assert_eq!(file.declares, ["a"]);
}

#[test]
fn a_variable_of_an_interface_type_is_not_abstract() {
    let file = read("package a\nvar V interface{ Foo() }\nvar A, B interface{}\ntype I interface{}\n");
    assert_eq!(file.exports, 4);
    assert_eq!(file.abstract_exports, 1);
}

#[test]
fn a_file_without_a_package_clause_does_not_win_the_choice_of_package() {
    let found = edges(&[
        ("go.mod", "module m\n"),
        ("main.go", "package main\nimport \"m/lib\"\n"),
        ("lib/a.go", "package lib\n"),
        ("lib/b.go", "// no package clause\n"),
    ]);
    assert_eq!(found, ["*.go -> lib/*.go"]);
}

#[test]
fn a_nested_module_does_not_use_the_inferred_root_path() {
    let found = edges(&[
        ("main.go", THREE_IMPORTS),
        ("pkg/x/x.go", "package x\n"),
        ("pkg/y/y.go", "package y\n"),
        ("nested/go.mod", "module example.com/nested\n"),
        ("nested/n.go", "package n\nimport \"github.com/acme/app/pkg/x\"\n"),
    ]);
    assert_eq!(found, ["*.go -> pkg/x/*.go", "*.go -> pkg/y/*.go"]);
}

#[test]
fn an_ignored_main_file_does_not_take_the_package_from_the_real_one() {
    let found = edges(&[
        ("go.mod", "module m\n"),
        ("app/app.go", "package app\nimport \"m/lib\"\n"),
        ("lib/generate.go", "//go:build ignore\n\npackage main\n"),
        ("lib/lib.go", "package lib\n"),
    ]);
    assert_eq!(found, ["app/*.go -> lib/*.go"]);
}

#[test]
fn a_duplicate_module_path_leads_to_the_importers_own_module_then_the_shallowest() {
    let found = edges(&[
        ("go.mod", "module example.com/m\n"),
        ("main.go", "package main\nimport \"example.com/m/util\"\n"),
        ("util/u.go", "package util\n"),
        ("copy/go.mod", "module example.com/m\n"),
        ("copy/util/u.go", "package util\n"),
        ("copy/use.go", "package copy\nimport \"example.com/m/util\"\n"),
        ("other/go.mod", "module example.com/n\n"),
        ("other/x.go", "package other\nimport \"example.com/m/util\"\n"),
    ]);
    assert_eq!(found, ["*.go -> util/*.go", "copy/*.go -> copy/util/*.go", "other/*.go -> util/*.go"]);
}

#[test]
fn generators_of_package_main_do_not_take_the_package_from_the_real_one() {
    let found = edges(&[
        ("go.mod", "module m\n"),
        ("app/app.go", "package app\nimport \"m/q\"\n"),
        ("q/q.go", "package q\n"),
        ("q/gen_a.go", "//go:build ignore\n\npackage main\n"),
        ("q/gen_b.go", "//go:build ignore\n\npackage main\n"),
    ]);
    assert_eq!(found, ["app/*.go -> q/*.go"]);
}

#[test]
fn a_test_file_of_the_packages_own_name_is_never_imported() {
    let dir = tree(&[
        ("go.mod", "module m\n"),
        ("main.go", "package main\nimport \"m/lib\"\n"),
        ("lib/a.go", "package lib\n"),
        ("lib/a_test.go", "package lib\n"),
    ]);
    let options = Options { include_tests: true, ..Options::default() };
    let tree = walk_tree(dir.path(), &options).unwrap();
    let parsed = parse_all(&tree);
    let (graph, _, _) = build_graph(&tree, &parsed, None);
    let paths: Vec<_> = graph.edges.iter().map(|(_, to, _)| graph.paths[*to as usize].as_str()).collect();
    assert_eq!(paths, ["lib/*.go"]);
}

#[test]
fn files_and_directories_that_start_with_an_underscore_are_skipped() {
    let dir = tree(&[
        ("go.mod", "module m\n"),
        ("main.go", "package main\n"),
        ("lib/_old.go", "package lib\n"),
        ("_examples/go.mod", "module m\n"),
        ("_examples/e.go", "package main\n"),
    ]);
    let tree = walk_tree(dir.path(), &Options::default()).unwrap();
    assert_eq!(tree.sources, ["main.go"]);
}
