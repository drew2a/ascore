//! How import specifiers become edges.

mod common;

use common::{scan, write_tree};

/// Scans a tree and returns (edges, type-only edges, external imports, unresolved relative).
fn resolve(files: &[(&str, &str)]) -> (u64, u64, u64, u64) {
    let dir = tempfile::tempdir().unwrap();
    write_tree(dir.path(), files);
    let r = scan(dir.path());
    (r.counts.edges, r.counts.type_only_edges, r.counts.external_imports, r.counts.unresolved_relative_imports)
}

const TARGET: &str = "export const b = 1;\n";

#[test]
fn relative_import_without_extension() {
    assert_eq!(resolve(&[("a.ts", "import { b } from './b';\nexport const c = b;\n"), ("b.ts", TARGET)]), (1, 0, 0, 0));
}

#[test]
fn relative_import_with_extension() {
    assert_eq!(resolve(&[("a.ts", "import { b } from './b.ts';\nexport const c = b;\n"), ("b.ts", TARGET)]), (1, 0, 0, 0));
}

#[test]
fn js_extension_in_a_typescript_file_resolves_to_the_ts_source() {
    assert_eq!(resolve(&[("a.ts", "import { b } from './b.js';\nexport const c = b;\n"), ("b.ts", TARGET)]), (1, 0, 0, 0));
}

#[test]
fn directory_import_resolves_to_index() {
    assert_eq!(
        resolve(&[("a.ts", "import { b } from './lib';\nexport const c = b;\n"), ("lib/index.ts", TARGET)]),
        (1, 0, 0, 0)
    );
}

#[test]
fn tsconfig_paths_alias() {
    let tsconfig = r#"{ "compilerOptions": { "baseUrl": ".", "paths": { "@/*": ["./src/*"] } } }"#;
    assert_eq!(
        resolve(&[
            ("tsconfig.json", tsconfig),
            ("src/a.ts", "import { b } from '@/util/b';\nexport const c = b;\n"),
            ("src/util/b.ts", TARGET),
        ]),
        (1, 0, 0, 0)
    );
}

#[test]
fn workspace_package_imported_by_its_package_json_name() {
    assert_eq!(
        resolve(&[
            ("package.json", r#"{ "name": "root", "workspaces": ["packages/*"] }"#),
            ("packages/app/package.json", r#"{ "name": "@shop/app" }"#),
            ("packages/app/src/a.ts", "import { b } from '@shop/core';\nexport const c = b;\n"),
            ("packages/core/package.json", r#"{ "name": "@shop/core", "main": "src/index.ts" }"#),
            ("packages/core/src/index.ts", TARGET),
        ]),
        (1, 0, 0, 0)
    );
}

#[test]
fn package_json_with_an_empty_name_does_not_capture_every_import() {
    assert_eq!(
        resolve(&[
            ("tools/package.json", r#"{ "name": "" }"#),
            ("src/a.ts", "import { b } from './b';\nexport const c = b;\n"),
            ("src/b.ts", TARGET),
        ]),
        (1, 0, 0, 0)
    );
}

#[test]
fn require_call() {
    assert_eq!(
        resolve(&[("a.js", "const b = require('./b');\nmodule.exports = b;\n"), ("b.js", "module.exports = 1;\n")]),
        (1, 0, 0, 0)
    );
}

#[test]
fn dynamic_import() {
    assert_eq!(
        resolve(&[("a.ts", "export const load = () => import('./b');\n"), ("b.ts", TARGET)]),
        (1, 0, 0, 0)
    );
}

#[test]
fn export_star_from_is_an_edge() {
    assert_eq!(resolve(&[("a.ts", "export * from './b';\n"), ("b.ts", TARGET)]), (1, 0, 0, 0));
}

#[test]
fn named_re_export_is_an_edge() {
    assert_eq!(resolve(&[("a.ts", "export { b } from './b';\n"), ("b.ts", TARGET)]), (1, 0, 0, 0));
}

#[test]
fn type_only_import_is_a_type_only_edge() {
    assert_eq!(
        resolve(&[("a.ts", "import type { B } from './b';\nexport type X = B;\n"), ("b.ts", "export interface B {}\n")]),
        (1, 1, 0, 0)
    );
}

#[test]
fn several_imports_of_one_file_make_one_edge() {
    assert_eq!(
        resolve(&[("a.ts", "import { b } from './b';\nimport './b.js';\nconst c = require('./b');\n"), ("b.ts", TARGET)]).0,
        1
    );
}

#[test]
fn npm_packages_and_builtins_are_counted_but_are_not_edges() {
    assert_eq!(
        resolve(&[
            ("a.ts", "import React from 'react';\nimport fs from 'node:fs';\nimport path from 'path';\n"),
            ("b.ts", TARGET),
        ]),
        (0, 0, 3, 0)
    );
}

#[test]
fn a_missing_relative_import_is_counted_as_unresolved() {
    assert_eq!(resolve(&[("a.ts", "import './nope';\nimport './style.css';\n")]), (0, 0, 0, 2));
}

#[test]
fn a_self_import_is_not_an_edge() {
    assert_eq!(resolve(&[("a.ts", "import './a';\n"), ("b.ts", TARGET)]).0, 0);
}

// Type-only rules.

fn loop_tree(a_imports_b: &str) -> ascore::Report {
    let dir = tempfile::tempdir().unwrap();
    write_tree(
        dir.path(),
        &[
            ("a.ts", a_imports_b),
            ("b.ts", "import { a } from './a';\nexport const b = a;\nexport type B = typeof a;\n"),
        ],
    );
    scan(dir.path())
}

const A_DECLS: &str = "export const a = 1;\nexport type A = 1;\nexport type A2 = 2;\n";

#[test]
fn import_with_every_name_typed_is_type_only() {
    let r = loop_tree(&format!("import {{ type A, type A2 }} from './b';\n{A_DECLS}"));
    assert_eq!(r.counts.edges, 2);
    assert_eq!(r.counts.type_only_edges, 1);
    assert_eq!(r.counts.cycles, 0, "the loop is closed by a type-only import");
}

#[test]
fn import_with_a_mixed_list_is_runtime() {
    let r = loop_tree(&format!("import {{ type B, b }} from './b';\n{A_DECLS}export const c = b;\n"));
    assert_eq!(r.counts.type_only_edges, 0);
    assert_eq!(r.counts.cycles, 1);
}

#[test]
fn import_naming_nothing_is_runtime() {
    let r = loop_tree(&format!("import './b';\n{A_DECLS}"));
    assert_eq!(r.counts.type_only_edges, 0);
    assert_eq!(r.counts.cycles, 1);
}

#[test]
fn import_type_and_value_import_of_one_file_is_runtime() {
    let r = loop_tree(&format!("import type {{ B }} from './b';\nimport {{ b }} from './b';\n{A_DECLS}export const c = b;\n"));
    assert_eq!(r.counts.edges, 2);
    assert_eq!(r.counts.type_only_edges, 0);
    assert_eq!(r.counts.cycles, 1);
}

#[test]
fn plain_import_type_closes_no_cycle() {
    let r = loop_tree(&format!("import type {{ B }} from './b';\n{A_DECLS}"));
    assert_eq!(r.counts.type_only_edges, 1);
    assert_eq!(r.counts.cycles, 0);
}
