//! Vue, Svelte and Astro components: their scripts are read, and an import of
//! a component is an edge.

mod common;

use common::{report_json, scan, tree};

/// Scans a tree and returns (edges, type-only edges, external imports, unresolved relative).
fn resolve(files: &[(&str, &str)]) -> (u64, u64, u64, u64) {
    let dir = tree(files);
    let r = scan(dir.path());
    (r.counts.edges, r.counts.type_only_edges, r.counts.external_imports, r.counts.unresolved_relative_imports)
}

/// The unused exports of a tree whose only entry is `main.ts`, as `file:name`.
fn unused_exports(files: &[(&str, &str)]) -> Vec<String> {
    let mut files = files.to_vec();
    files.push(("ascore.toml", "entries = [\"/main.ts\"]\n"));
    let dir = tree(&files);
    let report = report_json(dir.path());
    report["offenders"]["unused_exports"]
        .as_array()
        .unwrap()
        .iter()
        .map(|o| format!("{}:{}", o["file"].as_str().unwrap(), o["name"].as_str().unwrap()))
        .collect()
}

const TARGET: &str = "export const b = 1;\n";

#[test]
fn typescript_file_to_vue_component_to_typescript_file_is_a_chain() {
    let dir = tree(&[
        ("main.ts", "import App from './App.vue';\nexport const app = App;\n"),
        ("App.vue", "<script setup lang=\"ts\">\nimport { b } from './b';\n</script>\n\n<template>{{ b }}</template>\n"),
        ("b.ts", TARGET),
    ]);
    let r = scan(dir.path());
    // The depth counts the three files of the chain.
    assert_eq!((r.counts.edges, r.counts.unresolved_relative_imports, r.counts.max_depth), (2, 0, 3));
}

#[test]
fn import_that_only_the_template_uses_is_a_value_import() {
    let vue = "<script setup lang=\"ts\">\nimport Button from './Button.vue';\n</script>\n<template><Button /></template>\n";
    assert_eq!(resolve(&[("App.vue", vue), ("Button.vue", "<template><button /></template>\n")]), (1, 0, 0, 0));
}

#[test]
fn vue_merges_the_imports_of_both_scripts_in_javascript() {
    let vue = "<script>\nimport { b } from './b.js';\nexport default { name: 'App' };\n</script>\n\
               <script setup>\nimport { b } from './b.js';\nimport { c } from './c.js';\n</script>\n";
    assert_eq!(resolve(&[("App.vue", vue), ("b.js", TARGET), ("c.js", "export const c = 1;\n")]), (2, 0, 0, 0));
}

#[test]
fn vue_script_tag_with_a_source_imports_that_file() {
    assert_eq!(
        resolve(&[("App.vue", "<template><p /></template>\n<script src=\"./app.ts\" />\n"), ("app.ts", "export default {};\n")]),
        (1, 0, 0, 0)
    );
}

#[test]
fn vue_script_in_tsx_and_a_type_import() {
    let vue = "<script lang=\"tsx\">\nimport type { T } from './types';\nimport { b } from './b';\n\
               export default { render: () => <p>{b as T}</p> };\n</script>\n";
    assert_eq!(resolve(&[("App.vue", vue), ("b.ts", TARGET), ("types.ts", "export type T = number;\n")]), (2, 1, 0, 0));
}

#[test]
fn angle_bracket_in_an_attribute_does_not_end_the_tag() {
    let vue = "<script setup lang=\"ts\" generic=\"T extends Map<string, number>\">\nimport { b } from './b';\n</script>\n";
    assert_eq!(resolve(&[("App.vue", vue), ("b.ts", TARGET)]), (1, 0, 0, 0));
}

#[test]
fn script_inside_an_html_comment_is_not_read() {
    let vue = "<!-- <script>import './gone';</script> -->\n<script>\nimport { b } from './b';\n</script>\n";
    assert_eq!(resolve(&[("App.vue", vue), ("b.js", TARGET)]), (1, 0, 0, 0));
}

#[test]
fn svelte_reads_both_scripts_in_typescript() {
    let svelte = "<script module lang=\"ts\">\nimport { b } from './b';\nexport const shared = b;\n</script>\n\
                  <script lang=\"ts\">\nimport Child from './Child.svelte';\nimport type { T } from './types';\n</script>\n<Child />\n";
    assert_eq!(
        resolve(&[
            ("App.svelte", svelte),
            ("Child.svelte", "<p>child</p>\n"),
            ("b.ts", TARGET),
            ("types.ts", "export type T = number;\n"),
        ]),
        (3, 1, 0, 0)
    );
}

#[test]
fn svelte_reads_a_javascript_script() {
    let svelte = "<script context=\"module\">\nimport { b } from './b.js';\n</script>\n<script>\nimport { c } from './c.js';\n</script>\n";
    assert_eq!(resolve(&[("App.svelte", svelte), ("b.js", TARGET), ("c.js", "export const c = 1;\n")]), (2, 0, 0, 0));
}

#[test]
fn svelte_property_is_not_an_export_and_a_module_export_is() {
    let svelte = "<script module>\nexport const shared = 1;\nexport const spare = 2;\n</script>\n\
                  <script>\nexport let title;\n</script>\n<h1>{title}</h1>\n";
    assert_eq!(
        unused_exports(&[
            ("main.ts", "import App, { shared } from './App.svelte';\nexport const app = [App, shared];\n"),
            ("App.svelte", svelte),
        ]),
        ["App.svelte:spare"]
    );
}

#[test]
fn component_without_a_script_exports_itself() {
    assert_eq!(
        unused_exports(&[
            ("main.ts", "import { b } from './b';\nexport const c = b;\n"),
            ("b.ts", "import Used from './Used.vue';\nimport './Unused.vue';\nexport const b = Used;\n"),
            ("Used.vue", "<template><p /></template>\n"),
            ("Unused.vue", "<template><p /></template>\n"),
        ]),
        Vec::<String>::new()
    );
}

#[test]
fn astro_reads_the_frontmatter_and_the_processed_scripts() {
    let astro = "---\nimport Layout from './Layout.astro';\nimport type { T } from './types';\n\
                 if (!Astro.params.id) return Astro.redirect('/');\nimport { b } from './b';\n---\n\
                 <Layout>{b}</Layout>\n\
                 <script>\nimport { c } from './client';\n</script>\n\
                 <script src=\"./loaded.js\"></script>\n\
                 <script is:inline>\nimport './not-a-file';\n</script>\n\
                 <script src=\"https://example.com/x.js\"></script>\n";
    assert_eq!(
        resolve(&[
            ("page.astro", astro),
            ("Layout.astro", "<slot />\n"),
            ("types.ts", "export type T = number;\n"),
            ("b.ts", TARGET),
            ("client.ts", "export const c: number = 1;\n"),
            ("loaded.js", "console.log(1);\n"),
        ]),
        (5, 1, 0, 0)
    );
}

#[test]
fn astro_without_frontmatter_reads_its_script() {
    assert_eq!(resolve(&[("page.astro", "<p />\n<script>\nimport { b } from './b';\n</script>\n"), ("b.js", TARGET)]), (1, 0, 0, 0));
}

#[test]
fn finding_names_the_line_of_an_import_in_the_file_not_in_the_script() {
    let dir = tree(&[
        ("A.vue", "<template><B /></template>\n\n<script setup>\nimport B from './B.vue';\n</script>\n"),
        ("B.vue", "<template><A /></template>\n<script setup>\nimport A from './A.vue';\n</script>\n"),
    ]);
    let out = common::run(&["findings", dir.path().to_str().unwrap()]);
    let text = common::stdout(&out);
    assert!(text.contains("A.vue imports B.vue: line 4 `./B.vue`"), "{text}");
}

#[test]
fn extension_may_be_left_out_when_no_script_file_has_the_name() {
    assert_eq!(
        resolve(&[
            ("a.ts", "import B from './B';\nimport { c } from './c';\nexport const d = [B, c];\n"),
            ("B.vue", "<template><p /></template>\n"),
            ("c.ts", "export const c = 1;\n"),
            ("c.vue", "<template><p /></template>\n"),
        ]),
        (2, 0, 0, 0)
    );
}

#[test]
fn sveltekit_library_alias_leads_to_the_library_of_the_nearest_project() {
    assert_eq!(
        resolve(&[
            ("svelte.config.js", "export default {};\n"),
            ("src/lib/b.ts", TARGET),
            ("src/routes/+page.svelte", "<script>\nimport { b } from '$lib/b';\nimport logo from '$lib/logo.svg';\n</script>\n"),
            ("docs/svelte.config.js", "export default {};\n"),
            ("docs/src/lib/index.ts", "export const b = 2;\n"),
            ("docs/src/routes/+page.svelte", "<script lang=\"ts\">\nimport { b } from '$lib';\n</script>\n"),
        ]),
        (2, 0, 0, 1)
    );
}

#[test]
fn library_alias_outside_a_sveltekit_project_is_external() {
    assert_eq!(resolve(&[("src/lib/b.ts", TARGET), ("src/a.ts", "import { b } from '$lib/b';\nexport const c = b;\n")]), (0, 0, 1, 0));
}

#[test]
fn sveltekit_configuration_stays_a_file_of_the_graph() {
    let dir = tree(&[
        ("svelte.config.js", "import { x } from './mdsvex.config.js';\nexport default x;\n"),
        ("mdsvex.config.js", "export const x = {};\n"),
    ]);
    let r = scan(dir.path());
    assert_eq!((r.counts.files, r.counts.edges), (2, 1));
}

#[test]
fn tsconfig_of_the_repository_wins_over_the_sveltekit_default() {
    let tsconfig = r#"{ "compilerOptions": { "paths": { "$lib/*": ["./src/library/*"] } } }"#;
    assert_eq!(
        resolve(&[
            ("svelte.config.js", "export default {};\n"),
            ("tsconfig.json", tsconfig),
            ("src/library/b.ts", TARGET),
            ("src/a.ts", "import { b } from '$lib/b';\nexport const c = b;\n"),
        ]),
        (1, 0, 0, 0)
    );
}

#[test]
fn directory_index_wins_over_a_component_of_the_same_name() {
    let dir = tree(&[
        ("a.ts", "import B from './Button';\nimport d from './data';\nexport const a = [B, d];\n"),
        ("Button.vue", "<template><p /></template>\n"),
        ("Button/index.ts", "import { a } from '../a';\nexport default a;\n"),
        ("data.svelte", "<p />\n"),
    ]);
    let r = scan(dir.path());
    assert_eq!((r.counts.edges, r.counts.cycles, r.counts.unresolved_relative_imports), (2, 1, 1));
}

#[test]
fn comment_start_without_an_end_hides_no_script() {
    let svelte = "<script>\nimport { b } from './b.js';\n</script>\n<p>{'<!--'}</p>\n\
                  <script module>\nimport { c } from './c.js';\n</script>\n";
    assert_eq!(resolve(&[("App.svelte", svelte), ("b.js", TARGET), ("c.js", "export const c = 1;\n")]), (2, 0, 0, 0));
}

#[test]
fn script_tag_that_holds_data_is_not_read() {
    let svelte = "<svelte:head><script type=\"application/ld+json\">import './gone';</script></svelte:head>\n";
    assert_eq!(resolve(&[("App.svelte", svelte)]), (0, 0, 0, 0));
}

#[test]
fn spaces_around_the_equals_sign_of_an_attribute() {
    let vue = "<script lang = \"ts\">\nimport { b } from './b';\nexport const c: number = b;\n</script>\n";
    let astro = "<p />\n<script src = \"./b.ts\"></script>\n";
    assert_eq!(resolve(&[("App.vue", vue), ("page.astro", astro), ("b.ts", TARGET)]), (2, 0, 0, 0));
}

#[test]
fn astro_properties_interface_is_not_an_unused_export() {
    assert_eq!(
        unused_exports(&[
            ("main.ts", "import Card from './Card.astro';\nexport const c = Card;\n"),
            ("Card.astro", "---\nexport interface Props { title: string }\nexport const spare = 1;\n---\n<p />\n"),
        ]),
        ["Card.astro:spare"]
    );
}
