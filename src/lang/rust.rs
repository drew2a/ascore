//! Rust: parsed with `syn`, resolved by walking the module tree that the `mod`
//! declarations build, across the crates that the `Cargo.toml` files name.
//!
//! A `mod` declaration places a file in the tree and is not an import: the
//! dependencies are the paths, in `use` and in code. A path that leads through
//! a re-export ends at the file that declares the item.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::Path;

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use syn::visit::{self, Visit};
use syn::{Attribute, Item, Meta, UseTree, Visibility};

use super::{Import, Language, Project, Resolved, Resolver, SourceFile};

pub struct Rust;

impl Language for Rust {
    fn name(&self) -> &'static str {
        "rust"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["rs"]
    }

    fn manifests(&self) -> &'static [&'static str] {
        &["Cargo.toml"]
    }

    fn default_excludes(&self) -> &'static [&'static str] {
        &[]
    }

    /// What Cargo writes. A plain `target` is also a common module name.
    fn own_excludes(&self) -> &'static [&'static str] {
        &[
            "**/target/debug/",
            "**/target/release/",
            "**/target/*/debug/",
            "**/target/*/release/",
            "**/target/package/",
            "**/target/doc/",
        ]
    }

    fn test_excludes(&self) -> &'static [&'static str] {
        &[]
    }

    fn own_test_excludes(&self) -> &'static [&'static str] {
        &["tests.rs", "*_test.rs", "*_tests.rs", "**/benches/"]
    }

    fn follows_links(&self) -> bool {
        false
    }

    fn parse(&self, _path: &Path, text: &str) -> SourceFile {
        let mut reader = Reader::default();
        if let Ok(parsed) = syn::parse_file(text) {
            reader.read_items(&parsed.items);
            if is_test(&parsed.attrs) {
                reader.declare("test", "");
            }
            // A file of nothing but `mod x;` only marks its directory as a
            // module, like an empty `__init__.py`.
            reader.file.marker = !parsed.items.is_empty()
                && parsed.items.iter().all(|item| matches!(item, Item::Mod(module) if module.content.is_none()));
        }
        // The spans of a thread keep the text of every file it has parsed.
        proc_macro2::extra::invalidate_current_thread_spans();
        let mut file = reader.file;
        file.export_names = reader.exports.into_iter().collect();
        file.declares = reader.declares.into_iter().collect();
        for import in &mut file.imports {
            import.lines.sort_unstable();
            import.lines.dedup();
        }
        file
    }

    /// Files that only test code declares are no files of the graph, and a
    /// crate root always is one: the program starts there.
    fn settle(&self, files: &mut [SourceFile]) {
        let tree = ModuleTree::link(files);
        let production = tree.production();
        let markers: Vec<(usize, bool)> = tree
            .files
            .values()
            .map(|&module| {
                let file = tree.modules[module].file as usize;
                let is_root = tree.modules[module].parent.is_none();
                (file, !production.contains(&module) || files[file].marker && !is_root)
            })
            .collect();
        for (file, marker) in markers {
            files[file].marker = marker;
        }
    }

    fn resolver<'a>(&'a self, project: &'a Project<'a>) -> Box<dyn Resolver + 'a> {
        Box::new(ModuleTree::build(project))
    }
}

/// Stands between the inline module an import is written in and its path.
const SCOPE: &str = " > ";

/// Collects the paths of a file and what its modules declare.
///
/// `declares` holds one line per declaration, for [`ModuleTree`]. After the
/// kind comes the inline module it stands in (`.` for the file itself):
/// `mod . name test path-attribute` and `inline . name test path-attribute`,
/// where `test` is `-` for a module that is not only for tests, `test . ` when
/// the whole file is, `item . name`, `macro . name` for an exported macro,
/// `use . name path` and `glob . path`. The last two are `reuse` and `reglob`
/// when the `use` is not private.
#[derive(Default)]
struct Reader {
    file: SourceFile,
    scope: Vec<String>,
    declares: BTreeSet<String>,
    exports: BTreeSet<String>,
    /// The position of each import in `file.imports`, by specifier.
    seen: HashMap<String, usize>,
}

impl Reader {
    fn declare(&mut self, kind: &str, rest: &str) {
        let scope = if self.scope.is_empty() { ".".to_string() } else { self.scope.join("::") };
        self.declares.insert(format!("{kind} {scope} {rest}"));
    }

    fn add(&mut self, path: &str, whole: bool, line: usize) {
        let specifier = match self.scope.as_slice() {
            [] => path.to_string(),
            scope => format!("{}{SCOPE}{path}", scope.join("::")),
        };
        let line = line as u32;
        if let Some(&known) = self.seen.get(&specifier) {
            let import = &mut self.file.imports[known];
            import.whole |= whole;
            import.lines.push(line);
            return;
        }
        self.seen.insert(specifier.clone(), self.file.imports.len());
        self.file.imports.push(Import {
            specifier,
            type_only: false,
            unused_as_value: false,
            lazy: false,
            // Only the resolver knows which segment is the item.
            names: path.split("::").filter(|segment| !segment.is_empty()).map(str::to_string).collect(),
            whole,
            lines: vec![line],
        });
    }

    /// A path in code. One that starts with a type (`Vec::new`) names no
    /// module, and a type from another file has a `use` of its own.
    fn add_code_path(&mut self, segments: &[String], rooted: bool, line: usize) {
        let [first, _, ..] = segments else { return };
        if first.starts_with(|c: char| c.is_uppercase()) || PRIMITIVES.contains(&first.as_str()) {
            return;
        }
        let root = if rooted { "::" } else { "" };
        self.add(&format!("{root}{}", segments.join("::")), false, line);
    }

    fn read_items(&mut self, items: &[Item]) {
        for item in items {
            self.read_item(item);
        }
    }

    fn read_item(&mut self, item: &Item) {
        match item {
            Item::Mod(module) => self.read_module(module, is_test(&module.attrs)),
            _ if is_test(attributes(item)) => {}
            Item::Macro(call) if call.mac.path.is_ident("macro_rules") => {
                if let Some(name) = &call.ident {
                    let exported = call.attrs.iter().any(|attribute| attribute.path().is_ident("macro_export"));
                    self.declare("item", &plain(name));
                    if exported {
                        self.declare("macro", &plain(name));
                    }
                }
            }
            // `cfg_rt! { mod x; }` and `cfg_if! { if ... { mod x; } }`
            Item::Macro(call) => {
                self.visit_path(&call.mac.path);
                self.read_item_macro(&call.mac.tokens);
            }
            _ => {
                if let Some((name, visibility)) = named(item) {
                    let name = plain(name);
                    self.declare("item", &name);
                    if self.scope.is_empty() && !matches!(visibility, Visibility::Inherited) && self.exports.insert(name) {
                        self.file.exports += 1;
                        self.file.abstract_exports += u32::from(matches!(item, Item::Trait(_)));
                    }
                }
                self.visit_item(item);
            }
        }
    }

    /// Of a test module only the files it declares are read: they are to be
    /// known as test files.
    fn read_module(&mut self, module: &syn::ItemMod, test: bool) {
        let name = plain(&module.ident);
        let test_mark = if test { "test" } else { "-" };
        let paths = path_attributes(&module.attrs);
        let Some((_, items)) = &module.content else {
            for path in paths {
                self.declare("mod", &format!("{name} {test_mark} {path}"));
            }
            return;
        };
        self.declare("inline", &format!("{name} {test_mark} {}", paths[0]));
        self.scope.push(name);
        for item in items {
            match item {
                Item::Mod(inner) if test => self.read_module(inner, true),
                _ if test => {}
                _ => self.read_item(item),
            }
        }
        self.scope.pop();
    }

    fn read_item_macro(&mut self, tokens: &TokenStream) {
        if let Ok(inside) = syn::parse2::<syn::File>(tokens.clone()) {
            return self.read_items(&inside.items);
        }
        for tree in tokens.clone() {
            if let TokenTree::Group(group) = &tree
                && group.delimiter() == Delimiter::Brace
                && let Ok(inside) = syn::parse2::<syn::File>(group.stream())
            {
                self.read_items(&inside.items);
            } else {
                self.read_tokens(tree.into());
            }
        }
    }

    /// The paths among the arguments of a macro call, whatever its syntax.
    fn read_tokens(&mut self, tokens: TokenStream) {
        let mut path: Vec<String> = Vec::new();
        let (mut colons, mut line) = (0, 0);
        for tree in tokens {
            match &tree {
                TokenTree::Punct(punct) if punct.as_char() == ':' => {
                    colons += 1;
                    continue;
                }
                TokenTree::Ident(ident) if colons == 2 && !path.is_empty() => path.push(plain(ident)),
                _ => {
                    self.add_code_path(&path, false, line);
                    path.clear();
                    if let TokenTree::Ident(ident) = &tree {
                        path.push(plain(ident));
                        line = ident.span().start().line;
                    }
                }
            }
            colons = 0;
            if let TokenTree::Group(group) = tree {
                self.read_tokens(group.stream());
            }
        }
        self.add_code_path(&path, false, line);
    }

    fn read_use(&mut self, tree: &UseTree, prefix: &str, again: &str) {
        let join = |name: &syn::Ident| match prefix {
            "" | "::" => format!("{prefix}{}", plain(name)),
            _ if name == "self" => prefix.to_string(),
            _ => format!("{prefix}::{}", plain(name)),
        };
        let mut bind = |local: String, name: &syn::Ident| {
            let path = join(name);
            if local != "_" {
                self.declare(&format!("{again}use"), &format!("{local} {path}"));
            }
            self.add(&path, false, name.span().start().line);
        };
        match tree {
            UseTree::Path(path) => self.read_use(&path.tree, &join(&path.ident), again),
            UseTree::Name(name) => {
                let path = join(&name.ident);
                bind(path.rsplit("::").next().unwrap_or_default().to_string(), &name.ident);
            }
            UseTree::Rename(rename) => bind(plain(&rename.rename), &rename.ident),
            UseTree::Glob(glob) => {
                self.declare(&format!("{again}glob"), prefix);
                self.add(prefix, true, glob.star_token.span.start().line);
            }
            UseTree::Group(group) => {
                for tree in &group.items {
                    self.read_use(tree, prefix, again);
                }
            }
        }
    }
}

impl<'ast> Visit<'ast> for Reader {
    fn visit_item(&mut self, item: &'ast Item) {
        // Items inside a function come here too.
        if !is_test(attributes(item)) {
            visit::visit_item(self, item);
        }
    }

    fn visit_impl_item_fn(&mut self, function: &'ast syn::ImplItemFn) {
        if !is_test(&function.attrs) {
            visit::visit_impl_item_fn(self, function);
        }
    }

    fn visit_block(&mut self, block: &'ast syn::Block) {
        for statement in &block.stmts {
            let attributes = match statement {
                syn::Stmt::Local(local) => &local.attrs,
                syn::Stmt::Macro(call) => &call.attrs,
                _ => &Vec::new(),
            };
            if !is_test(attributes) {
                self.visit_stmt(statement);
            }
        }
    }

    fn visit_expr(&mut self, expression: &'ast syn::Expr) {
        if !is_test(expression_attributes(expression)) {
            visit::visit_expr(self, expression);
        }
    }

    fn visit_field(&mut self, field: &'ast syn::Field) {
        if !is_test(&field.attrs) {
            visit::visit_field(self, field);
        }
    }

    fn visit_field_value(&mut self, field: &'ast syn::FieldValue) {
        if !is_test(&field.attrs) {
            visit::visit_field_value(self, field);
        }
    }

    fn visit_variant(&mut self, variant: &'ast syn::Variant) {
        if !is_test(&variant.attrs) {
            visit::visit_variant(self, variant);
        }
    }

    fn visit_arm(&mut self, arm: &'ast syn::Arm) {
        if !is_test(&arm.attrs) {
            visit::visit_arm(self, arm);
        }
    }

    fn visit_item_use(&mut self, item: &'ast syn::ItemUse) {
        let prefix = if item.leading_colon.is_some() { "::" } else { "" };
        self.read_use(&item.tree, prefix, if matches!(item.vis, Visibility::Inherited) { "" } else { "re" });
    }

    fn visit_item_extern_crate(&mut self, item: &'ast syn::ItemExternCrate) {
        let name = plain(&item.ident);
        let local = item.rename.as_ref().map_or_else(|| name.clone(), |(_, local)| plain(local));
        self.declare("use", &format!("{local} ::{name}"));
        self.add(&format!("::{name}"), false, item.ident.span().start().line);
    }

    fn visit_item_macro(&mut self, item: &'ast syn::ItemMacro) {
        if !item.mac.path.is_ident("macro_rules") {
            visit::visit_item_macro(self, item);
        }
    }

    /// The tokens of `quote!` are code of the crate that calls the macro which
    /// this one defines, so the paths in them are not imports of this file.
    fn visit_macro(&mut self, call: &'ast syn::Macro) {
        self.visit_path(&call.path);
        let name = call.path.segments.last().map(|segment| plain(&segment.ident)).unwrap_or_default();
        if matches!(name.as_str(), "quote" | "quote_spanned" | "parse_quote" | "parse_quote_spanned") {
            return;
        }
        self.read_tokens(call.tokens.clone());
    }

    fn visit_path(&mut self, path: &'ast syn::Path) {
        if path.segments.len() > 1 {
            let segments: Vec<String> = path.segments.iter().map(|segment| plain(&segment.ident)).collect();
            self.add_code_path(&segments, path.leading_colon.is_some(), path.segments[0].ident.span().start().line);
        }
        visit::visit_path(self, path);
    }

    /// `pub(in a::b)` is not a use of `a::b`.
    fn visit_visibility(&mut self, _: &'ast Visibility) {}

    /// `#[rustfmt::skip]` and the like are names of tools.
    fn visit_attribute(&mut self, _: &'ast Attribute) {}
}

const PRIMITIVES: [&str; 17] = [
    "bool", "char", "str", "f32", "f64", "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64",
    "u128", "usize",
];

/// The name without the `r#` of a raw identifier.
fn plain(ident: &syn::Ident) -> String {
    let name = ident.to_string();
    name.strip_prefix("r#").map(str::to_string).unwrap_or(name)
}

fn named(item: &Item) -> Option<(&syn::Ident, &Visibility)> {
    Some(match item {
        Item::Const(item) => (&item.ident, &item.vis),
        Item::Enum(item) => (&item.ident, &item.vis),
        Item::Fn(item) => (&item.sig.ident, &item.vis),
        Item::Static(item) => (&item.ident, &item.vis),
        Item::Struct(item) => (&item.ident, &item.vis),
        Item::Trait(item) => (&item.ident, &item.vis),
        Item::Type(item) => (&item.ident, &item.vis),
        Item::Union(item) => (&item.ident, &item.vis),
        _ => return None,
    })
}

fn attributes(item: &Item) -> &[Attribute] {
    match item {
        Item::Const(item) => &item.attrs,
        Item::Enum(item) => &item.attrs,
        Item::ExternCrate(item) => &item.attrs,
        Item::Fn(item) => &item.attrs,
        Item::ForeignMod(item) => &item.attrs,
        Item::Impl(item) => &item.attrs,
        Item::Macro(item) => &item.attrs,
        Item::Mod(item) => &item.attrs,
        Item::Static(item) => &item.attrs,
        Item::Struct(item) => &item.attrs,
        Item::Trait(item) => &item.attrs,
        Item::Type(item) => &item.attrs,
        Item::Union(item) => &item.attrs,
        Item::Use(item) => &item.attrs,
        _ => &[],
    }
}

/// The attributes of the expressions that can stand as a statement.
fn expression_attributes(expression: &syn::Expr) -> &[Attribute] {
    use syn::Expr::*;
    match expression {
        Assign(expression) => &expression.attrs,
        Block(expression) => &expression.attrs,
        Call(expression) => &expression.attrs,
        ForLoop(expression) => &expression.attrs,
        If(expression) => &expression.attrs,
        Loop(expression) => &expression.attrs,
        Macro(expression) => &expression.attrs,
        Match(expression) => &expression.attrs,
        MethodCall(expression) => &expression.attrs,
        Return(expression) => &expression.attrs,
        Unsafe(expression) => &expression.attrs,
        While(expression) => &expression.attrs,
        _ => &[],
    }
}

/// `#[test]`, also of a library (`#[tokio::test]`), or a `#[cfg(...)]` that
/// holds in tests only.
fn is_test(attributes: &[Attribute]) -> bool {
    attributes.iter().any(|attribute| match &attribute.meta {
        Meta::List(list) if list.path.is_ident("cfg") => needs_test(list.tokens.clone()),
        meta => meta.path().segments.last().is_some_and(|segment| segment.ident == "test"),
    })
}

/// Whether the condition is `test`, or an `all(...)` with such a term.
fn needs_test(condition: TokenStream) -> bool {
    let trees: Vec<TokenTree> = condition.into_iter().collect();
    match trees.as_slice() {
        [TokenTree::Ident(name)] => name == "test",
        [TokenTree::Ident(name), TokenTree::Group(terms)] if name == "all" => {
            let terms: Vec<TokenTree> = terms.stream().into_iter().collect();
            terms
                .split(|tree| matches!(tree, TokenTree::Punct(comma) if comma.as_char() == ','))
                .any(|term| needs_test(term.iter().cloned().collect()))
        }
        _ => false,
    }
}

/// Where a module may lie: the value of `#[path = "..."]`, or the empty string
/// for the usual place. `#[cfg_attr(unix, path = "...")]` adds a place.
fn path_attributes(attributes: &[Attribute]) -> Vec<String> {
    let mut places = vec![String::new()];
    for attribute in attributes {
        match &attribute.meta {
            Meta::NameValue(syn::MetaNameValue {
                path,
                value: syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(value), .. }),
                ..
            }) if path.is_ident("path") => return vec![value.value()],
            Meta::List(list) if list.path.is_ident("cfg_attr") => {
                let trees: Vec<TokenTree> = list.tokens.clone().into_iter().collect();
                places.extend(trees.windows(3).filter_map(|trees| match trees {
                    [TokenTree::Ident(name), TokenTree::Punct(_), TokenTree::Literal(value)] if name == "path" => {
                        syn::parse2::<syn::LitStr>(TokenTree::from(value.clone()).into()).ok().map(|value| value.value())
                    }
                    _ => None,
                }));
            }
            _ => {}
        }
    }
    places
}

/// A module: a file, or a `mod x { ... }` inside one.
#[derive(Default)]
struct Module<'a> {
    file: u32,
    parent: Option<usize>,
    /// The modules declared here, several under one name when each has its own
    /// `cfg`, and none when the file is not in the scan.
    children: HashMap<&'a str, Vec<usize>>,
    /// Those of them that only tests have.
    test_children: HashSet<usize>,
    items: HashSet<&'a str>,
    /// In a crate root, the module of each macro under `#[macro_export]`.
    macros: HashMap<&'a str, usize>,
    /// What each `use` binds. One name can be bound twice under two `cfg`s.
    uses: HashMap<&'a str, Vec<Use<'a>>>,
    globs: Vec<Use<'a>>,
}

struct Use<'a> {
    path: &'a str,
    private: bool,
}

/// Where a name or a path leads.
#[derive(Clone, Copy)]
enum Found {
    Module(usize),
    /// An item that this module declares.
    Item(usize),
    External,
    Missing,
}

/// A `mod name;` as it is written.
struct Declaration<'a> {
    file: &'a str,
    module: usize,
    /// The directory that the inline modules around it stand for, below the
    /// directory of the file's own modules.
    inline: String,
    name: &'a str,
    attribute: &'a str,
    test: bool,
}

/// A library crate of the project.
struct Library {
    /// The directory of its package.
    directory: String,
    /// The name that code uses for it.
    name: String,
    root: usize,
}

/// The names looked up for one path, by the module they were looked up in and
/// whether from within it.
type Known = HashMap<(usize, String, bool), Option<Found>>;

/// The modules of all crates of the project.
struct ModuleTree<'a> {
    modules: Vec<Module<'a>>,
    /// The module of each file, by path.
    files: HashMap<&'a str, usize>,
    libraries: Vec<Library>,
    /// Directories of packages of the 2015 edition, where a `use` starts at
    /// the crate root.
    edition_2015: Vec<String>,
    sources: &'a [SourceFile],
}

impl<'a> ModuleTree<'a> {
    fn build(project: &'a Project<'a>) -> Self {
        let mut tree = Self::link(project.files);
        tree.read_manifests(project);
        tree
    }

    /// Joins the files by their `mod` declarations.
    fn link(files: &'a [SourceFile]) -> Self {
        let mut tree = Self {
            modules: Vec::new(),
            files: HashMap::new(),
            libraries: Vec::new(),
            edition_2015: Vec::new(),
            sources: files,
        };
        let rust = || files.iter().enumerate().filter(|(_, file)| file.path.ends_with(".rs"));
        for (number, file) in rust() {
            tree.files.insert(&file.path, tree.modules.len());
            tree.modules.push(Module { file: number as u32, ..Module::default() });
        }
        let mut declarations = Vec::new();
        for (_, file) in rust() {
            tree.read_declarations(file, &mut declarations);
        }
        let mut missing = Vec::new();
        let mut placed_by_attribute = HashSet::new();
        for declaration in declarations {
            match tree.child_file(&declaration, false) {
                Some(child) => {
                    if !declaration.attribute.is_empty() {
                        placed_by_attribute.insert(child);
                    }
                    tree.adopt(&declaration, child);
                }
                None => missing.push(declaration),
            }
        }
        // The modules of a crate root with a name of its own (`src/bin/a.rs`),
        // and of a file found through a `path` attribute, lie beside it.
        missing.retain(|declaration| {
            let file = tree.files[declaration.file];
            tree.modules[file].parent.is_none() || placed_by_attribute.contains(&file)
        });
        for declaration in missing {
            if let Some(child) = tree.child_file(&declaration, true) {
                tree.adopt(&declaration, child);
            }
        }
        for (_, file) in rust() {
            let module = tree.files[file.path.as_str()];
            let root = tree.root_of(module);
            for name in file.declares.iter().filter_map(|line| line.strip_prefix("macro ")?.split(' ').nth(1)) {
                tree.modules[root].macros.entry(name).or_insert(module);
            }
        }
        tree
    }

    fn adopt(&mut self, declaration: &Declaration<'a>, child: usize) {
        let module = declaration.module;
        // A file that two crates declare belongs to the first.
        if self.modules[child].parent.is_none() && self.root_of(module) != child {
            self.modules[child].parent = Some(module);
        }
        self.modules[module].children.entry(declaration.name).or_default().push(child);
        if declaration.test {
            self.modules[module].test_children.insert(child);
        }
    }

    fn read_declarations(&mut self, file: &'a SourceFile, declarations: &mut Vec<Declaration<'a>>) {
        let root = self.files[file.path.as_str()];
        // Each inline module with the directory it stands for.
        let mut scopes: HashMap<String, (usize, String)> = HashMap::from([(".".to_string(), (root, String::new()))]);
        // Sorted, so an outer inline module comes before those inside it.
        for line in file.declares.iter().filter_map(|line| line.strip_prefix("inline ")) {
            let fields: Vec<&str> = line.splitn(4, ' ').collect();
            let [scope, name, test, attribute] = fields[..] else { continue };
            let Some((parent, outer)) = scopes.get(scope) else { continue };
            let (parent, directory) = (*parent, format!("{outer}/{}", if attribute.is_empty() { name } else { attribute }));
            let module = self.modules.len();
            self.modules.push(Module { file: self.modules[root].file, parent: Some(parent), ..Module::default() });
            self.modules[parent].children.entry(name).or_default().push(module);
            if test == "test" {
                self.modules[parent].test_children.insert(module);
            }
            let inner = if scope == "." { name.to_string() } else { format!("{scope}::{name}") };
            scopes.insert(inner, (module, directory));
        }
        for line in &file.declares {
            let mut fields = line.splitn(4, ' ');
            let (Some(kind), Some(scope), Some(name)) = (fields.next(), fields.next(), fields.next()) else { continue };
            let Some((module, inline)) = scopes.get(scope) else { continue };
            let module = *module;
            let rest = fields.next().unwrap_or_default();
            match kind {
                "mod" => {
                    let (test, attribute) = rest.split_once(' ').unwrap_or((rest, ""));
                    self.modules[module].children.entry(name).or_default();
                    declarations.push(Declaration {
                        file: &file.path,
                        module,
                        inline: inline.clone(),
                        name,
                        attribute,
                        test: test == "test",
                    });
                }
                "item" => {
                    self.modules[module].items.insert(name);
                }
                "use" | "reuse" => {
                    let found = Use { path: rest, private: kind == "use" };
                    self.modules[module].uses.entry(name).or_default().push(found);
                }
                "glob" | "reglob" => self.modules[module].globs.push(Use { path: name, private: kind == "glob" }),
                _ => {}
            }
        }
    }

    /// The file of a `mod name;`. The modules of `a.rs` lie in `a/`, those of
    /// `lib.rs`, `main.rs`, `mod.rs` and of a file that is `beside` them in its
    /// own directory.
    fn child_file(&self, declaration: &Declaration, beside: bool) -> Option<usize> {
        let Declaration { file, inline, name, attribute, .. } = declaration;
        let (directory, file_name) = file.rsplit_once('/').unwrap_or(("", file));
        let stem = file_name.trim_end_matches(".rs");
        let find = |path: String| {
            let found = self.files.get(normalize(&path).as_str()).copied();
            found.filter(|&child| child != self.files[*file])
        };
        let base = if beside || matches!(stem, "lib" | "main" | "mod") || !attribute.is_empty() && inline.is_empty() {
            format!("{directory}/{inline}")
        } else {
            format!("{directory}/{stem}/{inline}")
        };
        if !attribute.is_empty() {
            return find(format!("{base}/{attribute}"));
        }
        find(format!("{base}/{name}.rs")).or_else(|| find(format!("{base}/{name}/mod.rs")))
    }

    /// The modules that are there when the crates are built without tests.
    fn production(&self) -> HashSet<usize> {
        let is_test = |module: &usize| {
            let file = &self.sources[self.modules[*module].file as usize];
            file.declares.iter().any(|line| line.starts_with("test "))
        };
        let mut open: Vec<usize> = self.files.values().copied().filter(|&file| self.modules[file].parent.is_none()).collect();
        let mut found = HashSet::new();
        while let Some(module) = open.pop() {
            if is_test(&module) || !found.insert(module) {
                continue;
            }
            let Module { children, test_children, .. } = &self.modules[module];
            open.extend(children.values().flatten().filter(|child| !test_children.contains(child)));
        }
        found
    }

    fn read_manifests(&mut self, project: &Project) {
        for manifest in project.manifests.iter().filter(|path| path.rsplit('/').next() == Some("Cargo.toml")) {
            let directory = manifest.rsplit_once('/').map_or("", |(directory, _)| directory);
            let Ok(text) = std::fs::read_to_string(project.root.join(manifest)) else { continue };
            let Ok(table) = text.parse::<toml::Table>() else { continue };
            let Some(package) = table.get("package") else { continue };
            let library = |key: &str| table.get("lib").and_then(|lib| lib.get(key)?.as_str());
            let Some(name) = library("name").or_else(|| package.get("name")?.as_str()) else { continue };
            let root = normalize(&format!("{directory}/{}", library("path").unwrap_or("src/lib.rs")));
            if let Some(&root) = self.files.get(root.as_str()) {
                self.libraries.push(Library { directory: directory.to_string(), name: name.replace('-', "_"), root });
            }
            if package.get("edition").is_none_or(|edition| edition.as_str() == Some("2015")) {
                self.edition_2015.push(directory.to_string());
            }
        }
    }

    /// The library of that name: that of the nearest package around the file,
    /// or else the first one.
    fn library(&self, name: &str, file: &str) -> Option<usize> {
        let named = || self.libraries.iter().filter(|library| library.name == name);
        let around = named().filter(|library| is_below(file, &library.directory));
        around.max_by_key(|library| library.directory.len()).or_else(|| named().next()).map(|library| library.root)
    }

    /// The module above a test file that is not in the scan, going by its
    /// path, and how many levels above.
    fn above_test(&self, path: &str) -> Option<(usize, usize)> {
        let directories = path.match_indices('/').rev().map(|(slash, _)| &path[..slash]);
        directories.enumerate().find_map(|(level, directory)| {
            let places = ["/mod.rs", "/lib.rs", "/main.rs", ".rs"];
            let found = places.iter().find_map(|end| self.files.get(format!("{directory}{end}").as_str()));
            found.map(|&module| (module, level + 1))
        })
    }

    /// Where a path in such a test file leads.
    fn follow_from_test(&self, file: &str, scope: &str, path: &str) -> Found {
        let mut known = Known::new();
        let inline = scope.split("::").filter(|name| !name.is_empty()).count();
        let supers = path.split("::").take_while(|segment| *segment == "super").count();
        match self.above_test(file) {
            Some((module, _)) if path.starts_with("crate::") => self.follow(Some(module), file, path, &mut known),
            Some((module, levels)) if supers >= inline + levels => {
                let rest: Vec<&str> = path.split("::").skip(inline + levels).collect();
                self.follow(Some(module), file, &format!("self::{}", rest.join("::")), &mut known)
            }
            _ if supers > 0 => Found::External,
            _ => self.follow(None, file, path, &mut known),
        }
    }

    fn root_of(&self, mut module: usize) -> usize {
        while let Some(parent) = self.modules[module].parent {
            module = parent;
        }
        module
    }

    fn is_within(&self, mut module: usize, outer: usize) -> bool {
        while module != outer {
            let Some(parent) = self.modules[module].parent else { return false };
            module = parent;
        }
        true
    }

    /// Whether the nearest package around the file is of the 2015 edition.
    fn is_2015(&self, module: usize) -> bool {
        let path = &self.sources[self.modules[module].file as usize].path;
        self.edition_2015.iter().any(|directory| {
            is_below(path, directory) && path[directory.len()..].trim_start_matches('/').starts_with("src/")
        })
    }

    /// Follows a path from the module it is written in, in this file. `known` holds
    /// what each name looked up on the way has led to.
    fn follow(&self, from: Option<usize>, file: &str, path: &str, known: &mut Known) -> Found {
        let (rooted, path) = path.strip_prefix("::").map_or((false, path), |rest| (true, rest));
        let mut segments = path.split("::").peekable();
        let first = segments.next().unwrap_or_default();
        let mut at = match (first, from) {
            ("crate", Some(from)) => Found::Module(self.root_of(from)),
            ("self" | "super", Some(from)) => {
                let mut module = if first == "self" { Some(from) } else { self.modules[from].parent };
                while segments.next_if_eq(&"super").is_some() {
                    module = module.and_then(|module| self.modules[module].parent);
                }
                module.map_or(Found::Missing, Found::Module)
            }
            _ => {
                let local = from.filter(|_| !rooted).and_then(|from| self.look_up(from, first, true, known));
                let in_crate = || self.library(first, file).map(Found::Module);
                let from_root = || {
                    let root = self.root_of(from.filter(|&from| self.is_2015(from))?);
                    self.look_up(root, first, true, known)
                };
                local.or_else(in_crate).or_else(from_root).unwrap_or(Found::External)
            }
        };
        for segment in segments {
            let Found::Module(module) = at else { break };
            let inside = from.is_some_and(|from| self.is_within(from, module));
            at = match self.look_up(module, segment, inside, known) {
                // A macro made the name, or the module passes on an item of a
                // library: the path depends on the module.
                None | Some(Found::External) => Found::Item(module),
                Some(found) => found,
            };
        }
        at
    }

    /// The name in the module, as seen by code that lies within the module or
    /// outside: a private `use` is for the module and those below it.
    fn look_up(&self, module: usize, name: &str, inside: bool, known: &mut Known) -> Option<Found> {
        let here = &self.modules[module];
        if let Some(child) = here.children.get(name) {
            return Some(child.first().map_or(Found::Missing, |&child| Found::Module(child)));
        }
        if here.items.contains(name) {
            return Some(Found::Item(module));
        }
        if let Some(&module) = here.macros.get(name) {
            return Some(Found::Item(module));
        }
        let key = (module, name.to_string(), inside);
        if let Some(found) = known.get(&key) {
            return *found;
        }
        // Until the answer is there, a re-export that leads back here finds nothing.
        known.insert(key.clone(), None);
        let found = self.look_up_imported(module, name, inside, known);
        known.insert(key, found);
        found
    }

    /// A name that the module has from a `use`.
    fn look_up_imported(&self, module: usize, name: &str, inside: bool, known: &mut Known) -> Option<Found> {
        let here = &self.modules[module];
        let visible = |import: &&Use| inside || !import.private;
        let file = self.sources[here.file as usize].path.as_str();
        let mut outside = None;
        for import in here.uses.get(name).into_iter().flatten().filter(visible) {
            match self.follow(Some(module), file, import.path, known) {
                found @ (Found::Module(_) | Found::Item(_)) => return Some(found),
                found => outside = Some(found),
            }
        }
        outside.or_else(|| {
            here.globs.iter().filter(visible).find_map(|glob| match self.follow(Some(module), file, glob.path, known) {
                Found::Module(target) => self.look_up(target, name, self.is_within(module, target), known),
                _ => None,
            })
        })
    }
}

impl Resolver for ModuleTree<'_> {
    fn resolve(&self, importer: &SourceFile, import: &Import) -> Resolved {
        let (scope, path) = import.specifier.split_once(SCOPE).unwrap_or(("", &import.specifier));
        let found = match self.files.get(importer.path.as_str()) {
            Some(&file) => {
                let inline = scope.split("::").filter(|name| !name.is_empty()).try_fold(file, |module, name| {
                    let children = self.modules[module].children.get(name)?;
                    children.iter().copied().find(|&child| self.modules[child].file == self.modules[file].file)
                });
                self.follow(inline, &importer.path, path, &mut Known::new())
            }
            None => self.follow_from_test(&importer.path, scope, path),
        };
        match found {
            Found::Module(module) | Found::Item(module) => Resolved::File(self.modules[module].file),
            Found::External => Resolved::External,
            Found::Missing => Resolved::Missing,
        }
    }

    /// The files this one declares as its modules, and theirs when such a
    /// file only marks a directory: the compiler reads them with this one.
    fn enclosing(&self, file: &SourceFile) -> Vec<u32> {
        let mut found = BTreeSet::new();
        let mut open: Vec<usize> = self.files.get(file.path.as_str()).copied().into_iter().collect();
        while let Some(module) = open.pop() {
            for &child in self.modules[module].children.values().flatten() {
                let number = self.modules[child].file;
                let is_inline = number == self.modules[module].file;
                let is_new = is_inline || found.insert(number);
                if is_new && (is_inline || self.sources[number as usize].marker) {
                    open.push(child);
                }
            }
        }
        found.into_iter().collect()
    }
}

fn is_below(path: &str, directory: &str) -> bool {
    directory.is_empty() || path.strip_prefix(directory).is_some_and(|rest| rest.starts_with('/'))
}

/// The path without empty, `.` and `..` parts.
fn normalize(path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            _ => parts.push(part),
        }
    }
    parts.join("/")
}
