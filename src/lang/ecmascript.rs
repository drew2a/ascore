//! JavaScript and TypeScript, also in the scripts of Vue, Svelte and Astro
//! components: parsed with `oxc_parser`, resolved with `oxc_resolver`.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::Path;

use oxc_allocator::Allocator;
use oxc_ast::ast::{
    Argument, CallExpression, Declaration, ExportDefaultDeclarationKind, Expression,
    ImportDeclarationSpecifier, ImportOrExportKind, Program, Statement,
};
use oxc_ast_visit::{Visit, walk};
use oxc_parser::{ParseOptions, Parser};
use oxc_semantic::SemanticBuilder;
use oxc_resolver::{
    AliasValue, ResolveError, ResolveOptions, Resolver as OxcResolver, TsconfigDiscovery,
};
use oxc_span::{SourceType, Span};
use rayon::prelude::*;

use crate::graph::EdgeKind;
use super::component::{self, Script};
use super::interface::{Import, Language, Project, Resolved, Resolver, SourceFile, offsets_to_lines};

pub struct Ecmascript;

impl Language for Ecmascript {
    fn name(&self) -> &'static str {
        "ecmascript"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["ts", "tsx", "mts", "cts", "js", "jsx", "mjs", "cjs", "vue", "svelte", "astro"]
    }

    fn manifests(&self) -> &'static [&'static str] {
        &["package.json"]
    }

    fn default_excludes(&self) -> &'static [&'static str] {
        &["node_modules", "bower_components", "*.min.js"]
    }

    fn test_excludes(&self) -> &'static [&'static str] {
        &[
            "*.test.*",
            "*.spec.*",
            "*.e2e.*",
            "*.stories.*",
            "__tests__",
            "__mocks__",
            "__fixtures__",
            "__snapshots__",
        ]
    }

    fn own_excludes(&self) -> &'static [&'static str] {
        &["dist", "build", "out", "coverage"]
    }

    fn own_test_excludes(&self) -> &'static [&'static str] {
        &["cypress", "playwright"]
    }

    fn parse(&self, path: &Path, text: &str) -> SourceFile {
        thread_local! {
            // The parser's arena, reused by every file a thread parses.
            static ALLOCATOR: RefCell<Allocator> = RefCell::new(Allocator::default());
        }
        ALLOCATOR.with_borrow_mut(|allocator| {
            allocator.reset();
            parse(allocator, path, text)
        })
    }

    fn resolver<'a>(&'a self, project: &'a Project<'a>) -> Box<dyn Resolver + 'a> {
        let packages = workspace_packages(project);
        let with_tsconfig = OxcResolver::new(resolve_options(project, &packages, true));
        let plain = with_tsconfig.clone_with_options(resolve_options(project, &packages, false));
        let mut kits: Vec<&str> = project
            .files
            .iter()
            .map(|file| file.path.rsplit_once('/').unwrap_or(("", &file.path)))
            .filter(|(_, name)| matches!(*name, "svelte.config.js" | "svelte.config.ts"))
            .map(|(directory, _)| directory)
            .collect();
        // The deepest first. The empty one is the root of the tree and holds every file.
        kits.sort_unstable_by_key(|directory| std::cmp::Reverse(directory.len()));
        let vue = project.files.iter().any(|file| file.path.ends_with(".vue"));
        Box::new(EcmascriptResolver { project, packages, kits, vue, with_tsconfig, plain })
    }
}

fn parse(allocator: &Allocator, path: &Path, text: &str) -> SourceFile {
    let mut file = SourceFile::default();
    match component::read(path, text) {
        Some(component) => {
            for script in &component.scripts {
                read_script(allocator, script, true, &mut file);
            }
            file.export_names.retain(|name| !component.read_by_framework.contains(&name.as_str()));
            for (source, offset) in component.sources {
                add_import(&mut file.imports, source, false, false, Vec::new(), true, &[offset]);
            }
            // The component is the default export of its file, whether a script says so or not.
            if !file.export_names.iter().any(|name| name == "default") {
                file.export_names.push("default".to_string());
                file.exports += 1;
            }
        }
        None => {
            let source_type = SourceType::from_path(path).unwrap_or_default();
            let whole = Script { text, offset: 0, source_type, exports: true, top_level_return: false };
            read_script(allocator, &whole, false, &mut file);
        }
    }
    file.imports.sort_unstable_by(|a, b| a.specifier.cmp(&b.specifier));
    for import in &mut file.imports {
        import.names.sort_unstable();
        import.names.dedup();
    }
    offsets_to_lines(text, &mut file.imports);
    file.export_names.sort_unstable();
    file.export_names.dedup();
    file
}

/// Adds an import to those of its file. The scripts of one file share them:
/// a module imported twice is one import.
fn add_import(
    imports: &mut Vec<Import>,
    specifier: &str,
    type_only: bool,
    unused: bool,
    names: Vec<String>,
    whole: bool,
    offsets: &[u32],
) {
    match imports.iter_mut().find(|i| i.specifier == specifier) {
        // A module imported both for types and for values is a value import.
        Some(existing) => {
            existing.type_only &= type_only;
            existing.unused_as_value &= unused;
            existing.names.extend(names);
            existing.whole |= whole;
            existing.lines.extend(offsets);
        }
        None => imports.push(Import {
            specifier: specifier.to_string(),
            type_only,
            unused_as_value: unused,
            lazy: false,
            test: false,
            names,
            whole,
            lines: offsets.to_vec(),
            file: None,
        }),
    }
}

/// Reads one script into its file. `in_component` says that a template
/// stands beside the script.
fn read_script(allocator: &Allocator, script: &Script, in_component: bool, file: &mut SourceFile) {
    let (text, source_type) = (script.text, script.source_type);
    let options = ParseOptions { allow_return_outside_function: script.top_level_return, ..ParseOptions::default() };
    let parsed = Parser::new(allocator, text, source_type).with_options(options).parse();
    let record = &parsed.module_record;
    let mut add = |specifier: &str, type_only: bool, unused: bool, names: Vec<String>, whole: bool, offsets: &[u32]| {
        let offsets: Vec<u32> = offsets.iter().map(|offset| offset + script.offset).collect();
        add_import(&mut file.imports, specifier, type_only, unused, names, whole, &offsets);
    };

    let mut uses = used_names(&parsed.program);
    // A template uses the names its script imports, and only the script is
    // read: there no import can be told unused.
    let unused_statements = if source_type.is_typescript() && !record.import_entries.is_empty() && !in_component {
        unused_import_statements(&parsed.program)
    } else {
        Vec::new()
    };
    for (specifier, requests) in &record.requested_modules {
        let type_only = requests.iter().all(|request| {
            // `import type { A } from` — or `import { type A, type B } from`,
            // where every imported name carries the modifier. An import
            // without names (`import "./x"`) runs the module: never type-only.
            request.is_type || (request.is_import && {
                let mut names = record
                    .import_entries
                    .iter()
                    .filter(|entry| entry.statement_span == request.statement_span)
                    .peekable();
                names.peek().is_some() && names.all(|entry| entry.is_type)
            })
        });
        // The same, but also an import whose names are all unused as values.
        let unused = type_only
            || requests.iter().all(|request| {
                request.is_import && unused_statements.contains(&request.statement_span)
            });
        // A request no statement above explains (`import x = require("y")`)
        // is taken as a whole.
        let (names, whole) = uses.remove(specifier.as_str()).unwrap_or((Vec::new(), true));
        let offsets: Vec<u32> = requests.iter().map(|request| request.statement_span.start).collect();
        add(specifier.as_str(), type_only, unused, names, whole, &offsets);
    }
    for dynamic in &record.dynamic_imports {
        if let Some(specifier) = string_literal(dynamic.module_request.source_text(text)) {
            add(specifier, false, false, Vec::new(), true, &[dynamic.span.start]);
        }
    }
    if text.contains("require(") || text.contains("require (") {
        let mut requires = RequireCalls { specifiers: Vec::new() };
        requires.visit_program(&parsed.program);
        for (specifier, offset) in requires.specifiers {
            add(&specifier, false, false, Vec::new(), true, &[offset]);
        }
    }
    if !script.exports {
        return;
    }

    // The name sits in the source at the export name's span (an identifier,
    // or a quoted string for `export { a as "b c" }`).
    file.export_names.extend(record
        .local_export_entries
        .iter()
        .chain(record.indirect_export_entries.iter())
        .filter_map(|entry| {
            if entry.export_name.is_default() {
                return Some("default".to_string());
            }
            let source = entry.export_name.span()?.source_text(text);
            Some(string_literal(source).unwrap_or(source).to_string())
        }));

    for statement in &parsed.program.body {
        match statement {
            Statement::ExportDeclaration(export) => match &export.declaration {
                Declaration::TSInterfaceDeclaration(_) | Declaration::TSTypeAliasDeclaration(_) => {
                    file.exports += 1;
                    file.abstract_exports += 1;
                }
                Declaration::ClassDeclaration(class) => {
                    file.exports += 1;
                    file.abstract_exports += u32::from(class.r#abstract);
                }
                Declaration::VariableDeclaration(variables) => {
                    file.exports += variables.declarations.len() as u32;
                }
                _ => file.exports += 1,
            },
            Statement::ExportNamedDeclaration(export) => {
                let count = export.specifiers.len() as u32;
                file.exports += count;
                if export.export_kind == ImportOrExportKind::Type {
                    file.abstract_exports += count;
                }
            }
            Statement::ExportDefaultDeclaration(export) => {
                file.exports += 1;
                if matches!(
                    export.declaration,
                    ExportDefaultDeclarationKind::TSInterfaceDeclaration(_)
                ) {
                    file.abstract_exports += 1;
                }
            }
            _ => {}
        }
    }
}

/// The spans of the import statements that bring in names and in which no
/// name has a value reference: the compiler drops them. A re-export of an
/// imported name (`export { X }`) is a value reference, so it keeps the import.
fn unused_import_statements(program: &Program) -> Vec<Span> {
    let semantic = SemanticBuilder::new().with_build_nodes(false).build(program).semantic;
    let scoping = semantic.scoping();
    let mut unused = Vec::new();
    for statement in &program.body {
        let Statement::ImportDeclaration(import) = statement else { continue };
        let Some(specifiers) = &import.specifiers else { continue };
        let used_as_value = specifiers.iter().any(|specifier| {
            let binding = match specifier {
                ImportDeclarationSpecifier::ImportSpecifier(s) => &s.local,
                ImportDeclarationSpecifier::ImportDefaultSpecifier(s) => &s.local,
                ImportDeclarationSpecifier::ImportNamespaceSpecifier(s) => &s.local,
            };
            binding.symbol_id.get().is_none_or(|symbol| {
                scoping.get_resolved_references(symbol).any(|reference| reference.is_value())
            })
        });
        if !specifiers.is_empty() && !used_as_value {
            unused.push(import.span);
        }
    }
    unused
}

/// What a file takes from each module it imports or re-exports, by
/// specifier: the names, and whether it takes the module as a whole. The
/// module record lists the names but its types cannot be named without a
/// direct dependency on `oxc_syntax`, so the statements are read instead.
fn used_names(program: &Program) -> BTreeMap<String, (Vec<String>, bool)> {
    let mut uses: BTreeMap<String, (Vec<String>, bool)> = BTreeMap::new();
    for statement in &program.body {
        match statement {
            Statement::ImportDeclaration(import) => {
                let Some(source) = import.source.value.as_str() else { continue };
                let entry = uses.entry(source.to_string()).or_default();
                match &import.specifiers {
                    None => entry.1 = true,
                    Some(specifiers) if specifiers.is_empty() => entry.1 = true,
                    Some(specifiers) => {
                        for specifier in specifiers {
                            match specifier {
                                ImportDeclarationSpecifier::ImportSpecifier(named) => {
                                    entry.0.push(named.imported.name().to_string())
                                }
                                ImportDeclarationSpecifier::ImportDefaultSpecifier(_) => {
                                    entry.0.push("default".to_string())
                                }
                                ImportDeclarationSpecifier::ImportNamespaceSpecifier(_) => {
                                    entry.1 = true
                                }
                            }
                        }
                    }
                }
            }
            Statement::ExportFromDeclaration(export) => {
                let Some(source) = export.source.value.as_str() else { continue };
                let entry = uses.entry(source.to_string()).or_default();
                entry.0.extend(export.specifiers.iter().map(|s| s.local.name().to_string()));
            }
            Statement::ExportAllDeclaration(export) => {
                let Some(source) = export.source.value.as_str() else { continue };
                uses.entry(source.to_string()).or_default().1 = true;
            }
            _ => {}
        }
    }
    uses
}

/// The content of a plain string literal (`'x'`, `"x"` or a template without
/// substitutions); `None` for a computed specifier, which cannot be resolved.
fn string_literal(source: &str) -> Option<&str> {
    let source = source.trim();
    let quote = source.chars().next()?;
    if source.len() < 2 || !matches!(quote, '\'' | '"' | '`') || !source.ends_with(quote) {
        return None;
    }
    let inner = &source[1..source.len() - 1];
    (!inner.contains(quote) && !inner.contains("${") && !inner.contains('\\')).then_some(inner)
}

/// Collects `require("literal")` calls anywhere in a file.
struct RequireCalls {
    /// Each with the offset of its call.
    specifiers: Vec<(String, u32)>,
}

impl<'a> Visit<'a> for RequireCalls {
    fn visit_call_expression(&mut self, call: &CallExpression<'a>) {
        if let Expression::Identifier(callee) = &call.callee
            && callee.name == "require"
            && call.arguments.len() == 1
        {
            match &call.arguments[0] {
                Argument::StringLiteral(literal) => {
                    if let Some(value) = literal.value.as_str() {
                        self.specifiers.push((value.to_string(), call.span.start));
                    }
                }
                Argument::TemplateLiteral(template) if template.expressions.is_empty() => {
                    if let Some(quasi) = template.quasis.first() {
                        self.specifiers.push((quasi.value.raw.to_string(), call.span.start));
                    }
                }
                _ => {}
            }
        }
        walk::walk_call_expression(self, call);
    }
}

/// Resolves the way TypeScript and Node do — relative paths, `tsconfig.json`
/// `paths`, `package.json` `imports`, index files, extension swaps — but
/// never through `node_modules`: whether dependencies happen to be installed
/// must not change the result.
struct EcmascriptResolver<'a> {
    project: &'a Project<'a>,
    /// `(name, directory)` of the packages of the tree itself.
    packages: Vec<(String, String)>,
    /// The directories of the SvelteKit projects of the tree, those with a
    /// `svelte.config.js`, the deepest first.
    kits: Vec<&'a str>,
    /// The tree has Vue components.
    vue: bool,
    with_tsconfig: OxcResolver,
    plain: OxcResolver,
}

impl Resolver for EcmascriptResolver<'_> {
    fn resolve(&self, importer: &SourceFile, import: &Import) -> Resolved {
        let specifier = import.specifier.as_str();
        // SvelteKit's `$lib` is `src/lib` of the project, unless a tsconfig
        // of the repository says otherwise. The tsconfig that says so by
        // default is generated and not in the repository.
        let kit = specifier
            .strip_prefix("$lib")
            .filter(|below| below.is_empty() || below.starts_with('/'))
            .zip(self.kits.iter().find(|kit| kit.is_empty() || importer.path.starts_with(&format!("{kit}/"))));
        let importer = self.project.root.join(&importer.path);
        let resolve = |specifier: &str| match self.with_tsconfig.resolve_file(&importer, specifier) {
            // A broken or unreachable tsconfig (for example one that extends
            // a package that is not installed) must not lose the file's
            // plain relative imports.
            Err(error) if is_tsconfig_error(&error) => self.plain.resolve_file(&importer, specifier),
            other => other,
        };
        let mut resolved = resolve(specifier);
        // Webpack lets a Vue component be imported without its extension.
        // It comes last, after every script file and directory index.
        if resolved.is_err() && self.vue {
            resolved = resolve(&format!("{specifier}.vue")).or(resolved);
        }
        if let (Err(_), Some((below, kit))) = (&resolved, kit) {
            let resolved = self.plain.resolve(self.project.root.join(kit), &format!("./src/lib{below}"));
            let file = resolved.ok().and_then(|resolution| self.project.file_at(resolution.path()));
            return file.map_or(Resolved::Missing, Resolved::File);
        }
        let file = match resolved {
            Ok(resolution) => self.project.file_at(resolution.path()),
            // A workspace package whose declared entry is build output that
            // is not there: fall back to its source entry.
            Err(_) => self
                .packages
                .iter()
                .find(|(name, _)| name == specifier)
                .and_then(|(_, directory)| {
                    let directory = self.project.root.join(directory);
                    ["./src/index", "./index"].into_iter().find_map(|entry| {
                        let resolution = self.plain.resolve(&directory, entry).ok()?;
                        self.project.file_at(resolution.path())
                    })
                }),
        };
        match file {
            Some(file) => Resolved::File(file),
            None if specifier.starts_with('.') => Resolved::Missing,
            None => Resolved::External,
        }
    }

    fn edge_kind(&self, importer: &SourceFile, import: &Import) -> EdgeKind {
        if import.type_only {
            EdgeKind::Marked
        } else if import.unused_as_value
            && !self.keeps_unused_imports(&self.project.root.join(&importer.path))
        {
            EdgeKind::Unmarked
        } else {
            EdgeKind::Value
        }
    }
}

impl EcmascriptResolver<'_> {
    /// The tsconfig that governs the file keeps imports that are never used
    /// as values (`verbatimModuleSyntax` and its older forms), or may turn a
    /// type into a value: with `emitDecoratorMetadata` the compiler emits the
    /// parameter types of a decorated class, which is how Angular and NestJS
    /// inject dependencies, and the import stays.
    fn keeps_unused_imports(&self, importer: &Path) -> bool {
        let Ok(Some(tsconfig)) = self.with_tsconfig.find_tsconfig(importer) else { return false };
        let options = &tsconfig.compiler_options;
        options.verbatim_module_syntax == Some(true)
            || options.emit_decorator_metadata == Some(true)
            || options.preserve_value_imports == Some(true)
            || matches!(options.imports_not_used_as_values.as_deref(), Some("preserve" | "error"))
    }
}

fn is_tsconfig_error(error: &ResolveError) -> bool {
    matches!(
        error,
        ResolveError::TsconfigNotFound(_)
            | ResolveError::TsconfigCircularExtend(_)
            | ResolveError::TsconfigSelfReference(_)
            | ResolveError::Json(_)
            | ResolveError::IOError(_)
    )
}

/// The packages of the tree itself: `(name, directory)` for every
/// `package.json` with a name, so that `import "@acme/ui"` between workspace
/// packages resolves without `node_modules` links.
fn workspace_packages(project: &Project) -> Vec<(String, String)> {
    let mut packages: Vec<(String, String)> = project
        .manifests
        .par_iter()
        .filter_map(|manifest| {
            let directory = manifest.strip_suffix("package.json")?.trim_end_matches('/');
            let text = std::fs::read_to_string(project.root.join(manifest)).ok()?;
            let json: serde_json::Value = serde_json::from_str(&text).ok()?;
            // An empty name would become an alias that matches every import.
            let name = json.get("name")?.as_str().filter(|name| !name.is_empty())?;
            Some((name.to_string(), directory.to_string()))
        })
        .collect();
    // If two packages claim one name, the first path wins on every machine.
    packages.sort();
    packages.dedup_by(|later, earlier| later.0 == earlier.0);
    packages
}

fn resolve_options(
    project: &Project,
    packages: &[(String, String)],
    tsconfig: bool,
) -> ResolveOptions {
    let strings = |items: &[&str]| items.iter().map(|s| (*s).to_string()).collect::<Vec<_>>();
    ResolveOptions {
        tsconfig: tsconfig.then_some(TsconfigDiscovery::Auto),
        alias: packages
            .iter()
            .map(|(name, directory)| {
                let directory = project.root.join(directory).to_string_lossy().into_owned();
                (name.clone(), vec![AliasValue::Path(directory)])
            })
            .collect(),
        condition_names: strings(&["import", "require", "node", "default"]),
        extensions: strings(&[
            ".ts", ".tsx", ".d.ts", ".mts", ".cts", ".js", ".jsx", ".mjs", ".cjs",
        ]),
        // TypeScript sources import their siblings by the name of the emitted file.
        extension_alias: vec![
            (".js".into(), strings(&[".ts", ".tsx", ".js", ".jsx"])),
            (".jsx".into(), strings(&[".tsx", ".jsx"])),
            (".mjs".into(), strings(&[".mts", ".mjs"])),
            (".cjs".into(), strings(&[".cts", ".cjs"])),
        ],
        main_fields: strings(&["source", "module", "main"]),
        // No `node_modules` lookup at all: see `EcmascriptResolver`.
        modules: Vec::new(),
        symlinks: false,
        builtin_modules: true,
        ..ResolveOptions::default()
    }
}
