//! An import the compiler erases (no name used as a value) is type-only, so
//! it forms no runtime cycle, unless the project's compiler settings keep it.

mod common;

use common::{scan, tree};

/// `a.ts` uses `B` at run time; `b.ts` imports `A` and uses it as given.
fn cycles(a_imports_b: &str, b_body: &str, extension: &str, extra: &[(&str, &str)]) -> u64 {
    let a_name = format!("a.{extension}");
    let b_name = format!("b.{extension}");
    let a_text = format!("{a_imports_b}\nexport class A {{}}\nexport const made = new B();\n");
    let b_text = format!("import {{ A }} from './a';\nexport class B {{}}\n{b_body}\n");
    let mut files = vec![(a_name.as_str(), a_text.as_str()), (b_name.as_str(), b_text.as_str())];
    files.extend_from_slice(extra);
    let dir = tree(&files);
    scan(dir.path()).counts.cycles
}

const IMPORT_B: &str = "import { B } from './b';";

#[test]
fn a_class_used_only_as_a_type_makes_no_cycle() {
    assert_eq!(cycles(IMPORT_B, "export let x: A | undefined;\nexport function f(a: A): A { return a }", "ts", &[]), 0);
}

#[test]
fn a_class_used_with_new_makes_a_cycle() {
    assert_eq!(cycles(IMPORT_B, "export const x = new A();", "ts", &[]), 1);
}

#[test]
fn extends_makes_a_cycle() {
    assert_eq!(cycles(IMPORT_B, "export class C extends A {}", "ts", &[]), 1);
}

#[test]
fn typeof_in_a_type_makes_no_cycle() {
    assert_eq!(cycles(IMPORT_B, "export let x: typeof A;", "ts", &[]), 0);
}

#[test]
fn an_unused_import_makes_no_cycle() {
    assert_eq!(cycles(IMPORT_B, "", "ts", &[]), 0);
}

#[test]
fn exporting_an_imported_name_makes_a_cycle() {
    assert_eq!(cycles(IMPORT_B, "export { A };", "ts", &[]), 1);
}

#[test]
fn a_call_makes_a_cycle() {
    assert_eq!(cycles(IMPORT_B, "export const x = A.make();", "ts", &[]), 1);
}

#[test]
fn a_javascript_file_is_never_inferred() {
    assert_eq!(cycles(IMPORT_B, "export let x;", "js", &[]), 1);
}

#[test]
fn verbatim_module_syntax_turns_the_inference_off() {
    let tsconfig = ("tsconfig.json", r#"{"compilerOptions":{"verbatimModuleSyntax":true}}"#);
    assert_eq!(cycles(IMPORT_B, "export let x: A | undefined;", "ts", &[tsconfig]), 1);
}

#[test]
fn emit_decorator_metadata_turns_the_inference_off() {
    let tsconfig = ("tsconfig.json", r#"{"compilerOptions":{"emitDecoratorMetadata":true}}"#);
    assert_eq!(cycles(IMPORT_B, "export let x: A | undefined;", "ts", &[tsconfig]), 1);
}

#[test]
fn a_setting_inherited_through_extends_turns_the_inference_off() {
    let base = ("base.json", r#"{"compilerOptions":{"importsNotUsedAsValues":"preserve"}}"#);
    let tsconfig = ("tsconfig.json", r#"{"extends":"./base.json"}"#);
    assert_eq!(cycles(IMPORT_B, "export let x: A | undefined;", "ts", &[base, tsconfig]), 1);
}

/// Two files that import each other; each uses the other's class only as a type.
fn pair(import: &str) -> ascore::Report {
    let a = format!("{import} {{ B }} from './b';\nexport class A {{}}\nexport let b: B;\n");
    let b = format!("{import} {{ A }} from './a';\nexport class B {{}}\nexport let a: A;\n");
    scan(tree(&[("a.ts", a.as_str()), ("b.ts", b.as_str())]).path())
}

#[test]
fn a_cycle_through_unmarked_type_imports_costs_half() {
    let r = pair("import");
    assert_eq!(r.counts.files_in_cycles, 0);
    assert_eq!(r.counts.files_in_potential_cycles, 2);
    assert_eq!(r.counts.unmarked_type_only_edges, 2);
    assert_eq!(r.counts.type_only_edges, 2);
    let acyclicity = r.metrics.acyclicity.score.unwrap();
    assert!(0.0 < acyclicity && acyclicity < 1.0, "{acyclicity}");
}

#[test]
fn a_cycle_through_import_type_costs_nothing() {
    let r = pair("import type");
    assert_eq!(r.counts.files_in_cycles, 0);
    assert_eq!(r.counts.files_in_potential_cycles, 0);
    assert_eq!(r.counts.unmarked_type_only_edges, 0);
    assert_eq!(r.counts.type_only_edges, 2);
    assert_eq!(r.metrics.acyclicity.score, Some(1.0));
}
