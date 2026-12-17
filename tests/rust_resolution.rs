//! How Rust paths are read and how they become edges.

mod common;

use std::path::Path;

use ascore::lang::rust::Rust;
use ascore::lang::{Language, SourceFile};
use ascore::resolve::build_graph;
use ascore::scan::{parse_all, walk_tree};
use ascore::Options;
use common::{report_json, tree};

fn read(text: &str) -> SourceFile {
    Rust.parse(Path::new("src/m.rs"), text)
}

fn specifiers(text: &str) -> Vec<String> {
    read(text).imports.into_iter().filter(|import| !import.test).map(|import| import.specifier).collect()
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
fn a_use_gives_one_import_per_name() {
    assert_eq!(
        specifiers("use crate::a::{self, b::C, d as e};\nuse super::x::*;\nuse ::log::info;\n"),
        ["crate::a", "crate::a::b::C", "crate::a::d", "super::x", "::log::info"]
    );
    let file = read("\nuse crate::a::B;\nfn f() { crate::a::B; }\n");
    assert_eq!(file.imports[0].lines, [2, 3]);
}

#[test]
fn a_path_in_code_is_an_import_unless_it_starts_with_a_type() {
    assert_eq!(specifiers("fn f() { a::g(); Vec::new(); u32::from(1); Self::h(); local(); }"), ["a::g"]);
}

#[test]
fn paths_in_macro_arguments_are_imports_and_quoted_code_is_not() {
    assert_eq!(specifiers("fn f() { println!(\"{}\", a::b(c::D)); quote! { x::y }; }"), ["a::b", "c::D"]);
}

#[test]
fn test_code_is_not_read() {
    let text = "#[cfg(test)] mod tests { use crate::a; }\n#[cfg(all(test, unix))] use crate::b;\n#[test] fn t() { c::d(); }\n\
                #[cfg(not(test))] use crate::e;\n";
    assert_eq!(specifiers(text), ["crate::e"]);
}

#[test]
fn exports_are_the_visible_items_of_the_file() {
    let file = read("pub trait T {}\npub(crate) struct S;\nfn private() {}\npub mod inner { pub fn f() {} }\n");
    assert_eq!(file.export_names, ["S", "T"]);
    assert_eq!((file.exports, file.abstract_exports), (2, 1));
}

#[test]
fn a_mod_declaration_is_not_an_import() {
    assert_eq!(edges(&[("src/lib.rs", "mod a;\npub fn f() {}\n"), ("src/a.rs", "pub fn g() { super::f(); }\n")]), [
        "src/a.rs -> src/lib.rs"
    ]);
}

#[test]
fn modules_are_found_in_every_place_the_compiler_looks() {
    let files = [
        ("src/lib.rs", "mod a;\nmod c;\n#[path = \"odd/name.rs\"]\nmod p;\nfn f() { a::b::g(); c::d::g(); p::g(); }\n"),
        ("src/a.rs", "pub mod b;\npub struct A;\n"),
        ("src/a/b.rs", "use super::A;\npub fn g() {}\n"),
        ("src/c/mod.rs", "pub mod d;\npub struct C;\n"),
        ("src/c/d.rs", "pub fn g() {}\n"),
        ("src/odd/name.rs", "pub fn g() {}\n"),
        ("src/bin/tool.rs", "mod part;\nfn main() { part::g(); }\n"),
        ("src/bin/part.rs", "pub fn g() {}\n"),
    ];
    assert_eq!(edges(&files), [
        "src/a/b.rs -> src/a.rs",
        "src/bin/tool.rs -> src/bin/part.rs",
        "src/lib.rs -> src/a/b.rs",
        "src/lib.rs -> src/c/d.rs",
        "src/lib.rs -> src/odd/name.rs",
    ]);
}

#[test]
fn modules_declared_inside_a_macro_call_are_found() {
    let files = [
        ("src/lib.rs", "cfg_rt! { mod a; }\ncfg_if! { if #[cfg(unix)] { mod b; } }\nfn f() { a::g(); b::g(); }\n"),
        ("src/a.rs", "pub fn g() {}\n"),
        ("src/b.rs", "pub fn g() {}\n"),
    ];
    assert_eq!(edges(&files), ["src/lib.rs -> src/a.rs", "src/lib.rs -> src/b.rs"]);
}

#[test]
fn a_path_through_a_reexport_ends_where_the_item_is_declared() {
    let files = [
        ("src/lib.rs", "mod a;\nmod b;\nmod c;\npub use a::A;\npub use b::*;\n"),
        ("src/a.rs", "use crate::B;\npub struct A;\n"),
        ("src/b.rs", "use crate::A;\npub struct B;\n"),
        ("src/c.rs", "use crate::{A, B};\npub struct C;\n"),
    ];
    assert_eq!(edges(&files), [
        "src/a.rs -> src/b.rs",
        "src/b.rs -> src/a.rs",
        "src/c.rs -> src/a.rs",
        "src/c.rs -> src/b.rs",
        "src/lib.rs -> src/a.rs",
        "src/lib.rs -> src/b.rs",
    ]);
}

#[test]
fn a_private_use_is_not_seen_from_outside() {
    // `a::*` brings `A` alone: `B` is a name that `a.rs` has for itself.
    let files = [
        ("src/lib.rs", "mod a;\nmod b;\nmod c;\npub use a::*;\npub use b::*;\n"),
        ("src/a.rs", "use crate::c::B;\npub struct A;\n"),
        ("src/b.rs", "pub struct B;\n"),
        ("src/c.rs", "pub struct B;\n"),
        ("examples/e.rs", "use pkg::B;\n"),
        ("Cargo.toml", "[package]\nname = \"pkg\"\nedition = \"2024\"\n"),
    ];
    assert!(edges(&files).contains(&"examples/e.rs -> src/b.rs".to_string()));
}

#[test]
fn a_module_that_passes_on_a_library_is_the_target() {
    let files = [("src/lib.rs", "mod a;\nmod b;\n"), ("src/a.rs", "pub use std::sync::Mutex;\n"), ("src/b.rs", "use crate::a::Mutex;\n")];
    assert_eq!(resolve(&files), (vec!["src/b.rs -> src/a.rs".to_string()], 1, 0));
}

#[test]
fn inline_modules_have_their_own_scope() {
    let files = [
        ("src/lib.rs", "mod a;\nmod m { use super::a::A; pub mod n { use super::super::a::A; } }\n"),
        ("src/a.rs", "pub struct A;\n"),
    ];
    assert_eq!(edges(&files), ["src/lib.rs -> src/a.rs"]);
}

#[test]
fn crates_of_one_workspace_import_each_other_by_name() {
    let files = [
        ("one/Cargo.toml", "[package]\nname = \"crate-one\"\nedition = \"2024\"\n"),
        ("one/src/lib.rs", "mod a;\npub use a::A;\n"),
        ("one/src/a.rs", "pub struct A;\n"),
        ("two/Cargo.toml", "[package]\nname = \"two\"\nedition = \"2024\"\n[lib]\npath = \"root.rs\"\n[dependencies]\ncrate-one = { path = \"../one\" }\n"),
        ("two/root.rs", "use crate_one::A;\nuse serde::Serialize;\n"),
    ];
    assert_eq!(resolve(&files), (vec!["one/src/lib.rs -> one/src/a.rs".into(), "two/root.rs -> one/src/a.rs".into()], 1, 0));
}

#[test]
fn a_use_starts_at_the_crate_root_in_the_2015_edition_only() {
    let files = |edition| {
        [
            ("Cargo.toml", edition),
            ("src/lib.rs", "mod a;\nmod log;\npub struct L;\n"),
            ("src/a.rs", "use log::info;\npub struct A;\n"),
            ("src/log.rs", "pub fn info() {}\n"),
        ]
    };
    assert_eq!(edges(&files("[package]\nname = \"p\"\n")), ["src/a.rs -> src/log.rs"]);
    assert_eq!(resolve(&files("[package]\nname = \"p\"\nedition = \"2021\"\n")), (vec![], 1, 0));
}

#[test]
fn a_file_of_module_declarations_only_is_not_a_file_of_the_graph() {
    let files = [
        ("ascore.toml", "entries = [\"src/lib.rs\"]\n"),
        ("src/lib.rs", "mod a;\nmod c;\n"),
        ("src/a/mod.rs", "pub mod b;\n"),
        ("src/a/b.rs", "use crate::c;\npub struct B;\n"),
        ("src/c.rs", "pub struct C;\n"),
        ("src/lost.rs", "use crate::c;\n"),
    ];
    let report = report_json(tree(&files).path());
    assert_eq!(report["counts"]["files"], 4);
    // `b.rs` is reached through the two `mod` declarations, `lost.rs` is not.
    assert_eq!(report["offenders"]["unreachable_files"], serde_json::json!(["src/lost.rs"]));
}

#[test]
fn reexports_in_a_circle_end() {
    let files = [("src/lib.rs", "mod a;\nmod b;\n"), ("src/a.rs", "pub use crate::b::*;\npub use crate::b::X;\n"), ("src/b.rs", "pub use crate::a::*;\npub use crate::a::X;\n")];
    assert_eq!(edges(&files), ["src/a.rs -> src/b.rs", "src/b.rs -> src/a.rs"]);
}

#[test]
fn a_file_with_a_syntax_error_imports_nothing() {
    assert_eq!(read("use crate::a;\nfn f( {\n").imports, []);
}

#[test]
fn a_module_of_the_same_name_that_is_not_in_the_scan_is_missing() {
    let files = [("src/lib.rs", "mod proto;\npub struct L;\n"), ("src/proto.rs", "mod proto;\nuse crate::L;\nuse self::proto::X;\n")];
    assert_eq!(resolve(&files), (vec!["src/proto.rs -> src/lib.rs".into()], 0, 1));
}

#[test]
fn a_missing_module_is_not_looked_for_beside_an_ordinary_file() {
    let files = [
        ("src/lib.rs", "mod a;\nmod util;\n"),
        ("src/a.rs", "mod util;\npub fn f() { util::g(); }\n"),
        ("src/util.rs", "use super::a::f;\npub fn g() {}\n"),
    ];
    assert_eq!(edges(&files), ["src/util.rs -> src/a.rs"]);
}

#[test]
fn files_that_only_tests_declare_are_not_files_of_the_graph() {
    let files = [
        ("src/lib.rs", "#[cfg(test)] mod test;\nmod helpers;\n#[cfg(test)] mod inline { mod deep; }\npub struct L;\n"),
        ("src/test.rs", "use crate::helpers::h;\nmod below;\n"),
        ("src/test/below.rs", "use crate::L;\n"),
        ("src/helpers.rs", "#![cfg(test)]\nuse crate::test::Q;\n"),
        ("src/inline/deep.rs", "use crate::L;\n"),
    ];
    let report = report_json(tree(&files).path());
    assert_eq!((&report["counts"]["files"], &report["counts"]["edges"]), (&1.into(), &0.into()));
}

#[test]
fn every_condition_that_needs_test_marks_test_code() {
    for code in [
        "#[cfg(all(unix, test))] use crate::b::B;",
        "#[cfg(all(unix, all(feature = \"x\", test)))] use crate::b::B;",
        "#[tokio::test] async fn t() { crate::b::g(); }",
        "fn f() { #[cfg(test)] { crate::b::g(); } }",
        "fn f() { #[cfg(test)] let x = crate::b::g(); }",
        "fn f() { #[cfg(test)] crate::b::g(); }",
        "#[cfg(test)] extern \"C\" { fn q(x: crate::b::B); }",
        "struct S { #[cfg(test)] b: crate::b::B }",
    ] {
        assert_eq!(specifiers(code), [""; 0], "{code}");
    }
    assert_eq!(specifiers("#[cfg(any(test, unix))] use crate::b::B;"), ["crate::b::B"]);
}

const ENTRY: (&str, &str) = ("ascore.toml", "entries = [\"src/lib.rs\"]\n");

#[test]
fn every_variant_of_a_module_is_reached() {
    for declaration in [
        "#[cfg(unix)] #[path = \"unix.rs\"] mod imp;\n#[cfg(windows)] #[path = \"windows.rs\"] mod imp;\n",
        "#[cfg_attr(unix, path = \"unix.rs\")] #[cfg_attr(windows, path = \"windows.rs\")] mod imp;\n",
    ] {
        let lib = format!("{declaration}pub struct L;\nfn f() {{ imp::g(); }}\n");
        let files = [ENTRY, ("src/lib.rs", &lib), ("src/unix.rs", "use super::L;\n"), ("src/windows.rs", "use super::L;\n")];
        assert_eq!(edges(&files), ["src/lib.rs -> src/unix.rs", "src/unix.rs -> src/lib.rs", "src/windows.rs -> src/lib.rs"]);
        assert_eq!(report_json(tree(&files).path())["offenders"]["unreachable_files"], serde_json::json!([]));
    }
}

#[test]
fn a_path_attribute_on_an_inline_module_names_its_directory() {
    let files = [
        ("src/lib.rs", "#[path = \"plat\"] mod imp { pub mod unix; }\nfn f() { imp::unix::g(); }\n"),
        ("src/plat/unix.rs", "pub fn g() {}\n"),
    ];
    assert_eq!(edges(&files), ["src/lib.rs -> src/plat/unix.rs"]);
}

#[test]
fn an_export_that_only_a_test_file_uses_is_used() {
    let files = [
        ENTRY,
        ("src/lib.rs", "mod a;\nmod b;\n"),
        ("src/a.rs", "pub fn f() {}\npub fn unused() {}\n"),
        ("src/b.rs", "mod tests;\npub fn g() {}\n"),
        ("src/tests.rs", "use crate::a::f;\n"),
        ("src/b/tests.rs", "mod inner { use super::super::g; }\n"),
    ];
    let unused = &report_json(tree(&files).path())["offenders"]["unused_exports"];
    assert_eq!(unused, &serde_json::json!([{ "file": "src/a.rs", "name": "unused" }]));
}

#[test]
fn a_macro_is_found_by_its_path() {
    let files = [
        ("src/lib.rs", "mod m;\nmod b;\nmod c;\n"),
        ("src/m.rs", "#[macro_export] macro_rules! mm { () => {} }\nmacro_rules! nn { () => {} }\npub(crate) use nn;\n"),
        ("src/b.rs", "fn f() { crate::mm!(); }\n"),
        ("src/c.rs", "crate::m::nn!();\n"),
    ];
    assert_eq!(edges(&files), ["src/b.rs -> src/m.rs", "src/c.rs -> src/m.rs"]);
}

#[test]
fn a_crate_root_of_any_name_is_a_file_of_the_graph() {
    let files = [
        ("Cargo.toml", "[package]\nname = \"k\"\nedition = \"2024\"\n[lib]\npath = \"src/k.rs\"\n"),
        ("ascore.toml", "entries = [\"src/k.rs\"]\n"),
        ("src/k.rs", "pub mod a;\npub mod b;\n"),
        ("src/a.rs", "use crate::b::B;\n"),
        ("src/b.rs", "pub struct B;\n"),
    ];
    let report = report_json(tree(&files).path());
    assert_eq!(report["counts"]["files"], 3);
    assert_eq!(report["offenders"]["unreachable_files"], serde_json::json!([]));
}

#[test]
fn a_package_finds_its_own_library_before_another_of_the_same_name() {
    let manifest = "[package]\nname = \"dup\"\nedition = \"2024\"\n";
    let files = [
        ("x/Cargo.toml", manifest),
        ("x/src/lib.rs", "pub struct X;\n"),
        ("y/Cargo.toml", manifest),
        ("y/src/lib.rs", "pub struct Y;\n"),
        ("y/src/main.rs", "use dup::Y;\n"),
    ];
    assert_eq!(edges(&files), ["y/src/main.rs -> y/src/lib.rs"]);
}

#[test]
fn build_output_for_another_target_is_not_scanned() {
    let files = [("src/lib.rs", "pub struct L;\n"), ("target/x86_64-unknown-linux-musl/debug/build/z/out/gen.rs", "pub struct G;\n")];
    assert_eq!(report_json(tree(&files).path())["counts"]["files"], 1);
}

const PACKAGE: (&str, &str) = ("Cargo.toml", "[package]\nname = \"pkg\"\nedition = \"2024\"\n");

#[test]
fn paths_among_the_arguments_of_an_item_macro_are_imports() {
    for code in ["lazy_static! { static ref X: crate::a::A = crate::a::mk(); }", "impl_it!(crate::a::A);"] {
        let files = [("src/lib.rs", "mod a;\nmod b;\n"), ("src/a.rs", "pub struct A;\n"), ("src/b.rs", code)];
        assert_eq!(edges(&files), ["src/b.rs -> src/a.rs"], "{code}");
    }
}

#[test]
fn a_module_for_tests_does_not_hide_the_real_one() {
    for lib in [
        "#[cfg(test)] pub mod a;\n#[cfg(not(test))] mod a;\nmod b;\n",
        "#[cfg(not(test))] mod a;\n#[cfg(test)] mod a { pub struct A; }\nmod b;\n",
        "#[cfg_attr(test, path = \"mock.rs\")] mod a;\nmod b;\n",
    ] {
        let files = [
            ("src/lib.rs", lib),
            ("src/a.rs", "pub struct A;\n"),
            ("src/b.rs", "use crate::a::A;\npub struct B;\n"),
            ("src/mock.rs", "#![cfg(test)]\nuse crate::b::B;\n"),
        ];
        assert_eq!(edges(&files), ["src/b.rs -> src/a.rs"], "{lib}");
    }
}

#[test]
fn a_mock_placed_by_a_test_attribute_is_a_test_file() {
    let files = [
        ("src/lib.rs", "#[cfg_attr(test, path = \"mock.rs\")] mod real;\npub struct L;\n"),
        ("src/real.rs", "pub struct R;\n"),
        ("src/mock.rs", "use crate::L;\n"),
    ];
    assert_eq!(edges(&files), [""; 0]);
}

#[test]
fn the_helper_of_a_test_file_is_a_test_file() {
    let files = [
        ("src/lib.rs", "#[cfg(test)] mod foo_tests;\npub struct L;\n"),
        ("src/foo_tests.rs", "mod helper;\n"),
        ("src/foo_tests/helper.rs", "use crate::L;\n"),
    ];
    assert_eq!(report_json(tree(&files).path())["counts"]["files"], 1);
}

#[test]
fn a_test_item_of_a_trait_or_an_impl_makes_no_import() {
    for code in [
        "trait T { #[cfg(test)] fn f(x: crate::b::B); }",
        "impl S { #[cfg(test)] const X: crate::b::B = crate::b::B; }",
    ] {
        assert_eq!(specifiers(code), [""; 0], "{code}");
    }
}

#[test]
fn a_glob_over_an_enum_does_not_take_the_whole_file() {
    let files = [
        ENTRY,
        ("src/lib.rs", "mod a;\nmod b;\nfn f() { b::g(); }\n"),
        ("src/a.rs", "pub enum E { X }\npub fn unused() {}\n"),
        ("src/b.rs", "use crate::a::E::*;\npub fn g() {}\n"),
    ];
    let unused = &report_json(tree(&files).path())["offenders"]["unused_exports"];
    assert_eq!(unused, &serde_json::json!([{ "file": "src/a.rs", "name": "unused" }]));
}

#[test]
fn what_a_test_function_calls_is_used() {
    let files = [
        PACKAGE,
        ENTRY,
        ("src/lib.rs", "pub mod a;\n"),
        ("src/a.rs", "pub fn f() {}\npub fn g() {}\npub fn unused() {}\n"),
        ("src/b.rs", "#[test] fn t() { crate::a::g(); }\n"),
        ("tests/it.rs", "#[test] fn t() { pkg::a::f(); }\n"),
    ];
    let files = [&files[..2], &[("src/lib.rs", "pub mod a;\nmod b;\n")], &files[3..]].concat();
    let unused = &report_json(tree(&files).path())["offenders"]["unused_exports"];
    assert_eq!(unused, &serde_json::json!([{ "file": "src/a.rs", "name": "unused" }]));
}

#[test]
fn a_private_name_is_not_seen_through_a_glob() {
    let files = [
        ("src/lib.rs", "mod a;\nmod b;\nmod c;\nmod d;\n"),
        ("src/a.rs", "pub use crate::b::*;\npub use crate::c::*;\n"),
        ("src/b.rs", "fn helper() {}\n"),
        ("src/c.rs", "pub fn helper() {}\n"),
        ("src/d.rs", "use crate::a::helper;\n"),
    ];
    assert_eq!(edges(&files), ["src/a.rs -> src/b.rs", "src/a.rs -> src/c.rs", "src/d.rs -> src/c.rs"]);
}

#[test]
fn an_extern_crate_name_holds_in_the_whole_crate() {
    let files = [
        PACKAGE,
        ("src/lib.rs", "extern crate self as me;\nmod a;\nmod b;\n"),
        ("src/a.rs", "pub struct A;\n"),
        ("src/b.rs", "use me::a::A;\n"),
    ];
    assert_eq!(edges(&files), ["src/b.rs -> src/a.rs"]);
}

#[test]
fn test_modules_are_scanned_when_tests_are() {
    let files = [("src/lib.rs", "mod a;\n"), ("src/a.rs", "#[cfg(test)] mod checks;\npub struct A;\n"), ("src/a/checks.rs", "use super::A;\n")];
    let dir = tree(&files);
    assert_eq!(report_json(dir.path())["counts"]["files"], 2);
    std::fs::write(dir.path().join("ascore.toml"), "include_tests = true\n").unwrap();
    assert_eq!(report_json(dir.path())["counts"]["files"], 3);
}

#[test]
fn a_package_is_known_only_to_those_that_depend_on_it() {
    let files = [
        ("w/Cargo.toml", "[package]\nname = \"core\"\nedition = \"2024\"\n"),
        ("w/src/lib.rs", "pub mod fmt;\n"),
        ("w/src/fmt.rs", "pub struct F;\n"),
        ("v/Cargo.toml", "[package]\nname = \"v\"\nedition = \"2024\"\n"),
        ("v/src/lib.rs", "use core::fmt;\n"),
        ("u/Cargo.toml", "[package]\nname = \"u\"\nedition = \"2024\"\n[dependencies]\nmine = { package = \"core\", path = \"../w\" }\n"),
        ("u/src/lib.rs", "use mine::fmt::F;\n"),
    ];
    assert_eq!(edges(&files), ["u/src/lib.rs -> w/src/fmt.rs"]);
}

#[test]
fn a_2015_crate_outside_src_starts_its_paths_at_the_root() {
    let files = [
        ("Cargo.toml", "[package]\nname = \"old\"\nedition = \"2015\"\n[lib]\npath = \"lib.rs\"\n"),
        ("lib.rs", "mod a;\nmod log;\n"),
        ("a.rs", "use log::info;\n"),
        ("log.rs", "pub fn info() {}\n"),
    ];
    assert_eq!(edges(&files), ["a.rs -> log.rs"]);
}

#[test]
fn the_directory_of_an_inline_module_starts_at_that_of_the_file() {
    let files = [
        ("src/lib.rs", "mod a;\n"),
        ("src/a.rs", "#[path = \"plat\"] mod imp { pub mod unix; }\nfn f() { imp::unix::g(); }\n"),
        ("src/plat/unix.rs", "pub fn g() {}\n"),
    ];
    assert_eq!(edges(&files), ["src/a.rs -> src/plat/unix.rs"]);
}

#[test]
fn super_in_a_module_inside_a_function_is_the_file() {
    let files = [("src/lib.rs", "mod b;\n"), ("src/b.rs", "pub struct Q;\nfn f() { mod x { use super::Q; } }\n")];
    assert_eq!(edges(&files), [""; 0]);
}

#[test]
fn variants_of_an_inline_module_are_read_as_one() {
    let files = [
        ("src/lib.rs", "#[cfg(not(test))] mod imp { pub mod real; }\n#[cfg(test)] mod imp { pub struct Fake; }\nfn f() { imp::real::g(); }\n"),
        ("src/imp/real.rs", "pub fn g() {}\n"),
    ];
    assert_eq!(edges(&files), ["src/lib.rs -> src/imp/real.rs"]);
}

#[test]
fn a_glob_in_a_test_file_takes_the_whole_module() {
    let files = [
        ENTRY,
        ("src/lib.rs", "mod a;\npub fn top() {}\n"),
        ("src/a.rs", "#[cfg(test)] mod tests;\npub fn helper() {}\n"),
        ("src/a/tests.rs", "use super::*;\nuse crate::*;\n#[test] fn t() { helper(); top(); }\n"),
    ];
    assert_eq!(report_json(tree(&files).path())["offenders"]["unused_exports"], serde_json::json!([]));
}

#[test]
fn a_module_called_main_has_a_directory_of_its_own() {
    let files = [
        ("src/lib.rs", "mod ui;\npub struct L;\n"),
        ("src/ui/mod.rs", "pub mod main;\npub struct U;\n"),
        ("src/ui/main.rs", "mod panel;\nfn f() { panel::g(); }\n"),
        ("src/ui/main/panel.rs", "use crate::L;\npub fn g() {}\n"),
    ];
    assert_eq!(edges(&files), ["src/ui/main.rs -> src/ui/main/panel.rs", "src/ui/main/panel.rs -> src/lib.rs"]);
}
