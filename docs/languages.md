# How ascore reads each language

The table of languages is in the [README](../README.md). This page says what counts as an import in each, and how a new language is added.

## TypeScript and JavaScript

Files: `.ts`, `.tsx`, `.mts`, `.cts`, `.js`, `.jsx`, `.mjs`, `.cjs`.

[What the number means](score.md#definitions) describes the rules, because its examples are TypeScript. They were checked on 81 merged pull requests.

### Vue, Svelte and Astro components

Files: `.vue`, `.svelte`, `.astro`.

A component is not another language. Its scripts are JavaScript or TypeScript, and ascore reads them like any other file. The template is not read.

- Vue: every `<script>` and `<script setup>` block. `lang="ts"`, `"tsx"` or `"jsx"` picks the dialect. The imports of the blocks are merged. `<script src="./x.ts">` is an import of that file.
- Svelte: `<script>` and the module script (`<script module>` or `context="module"`), with `lang="ts"` for TypeScript.
- Astro: the frontmatter between the two `---` lines, which is TypeScript, and every `<script>` that Astro processes: one with no attribute, or with `src` alone and a relative path. A script with any other attribute (`is:inline`, `type`, `define:vars`) goes to the browser as it is and is not read.
- A script tag inside an HTML comment is not read, nor one whose `type` is not JavaScript (`application/ld+json`).
- `import Button from './Button.vue'` is an edge, from a component and from a plain file alike. The `.vue` extension may be left out, as webpack allows, when no script file and no directory index has that name.
- A component is the default export of its file. The named exports of a Vue script, a Svelte module script and an Astro frontmatter count too. `export let` in a Svelte instance script declares a property and is no export. `Props` in an Astro frontmatter is read by Astro itself and is never reported as unused.
- An import in a component is never taken for a type because nothing in the script uses it as a value: the template may use it. `import type` is still a type import.
- In a SvelteKit project, a directory with a `svelte.config.js` or `svelte.config.ts`, `$lib` is `src/lib` of that directory, unless a tsconfig of the repository leads it elsewhere. The tsconfig that says so by default is generated and not in the repository, so ascore does not wait for it.

The reader was run on four repositories, against release 0.9.2 (`notes/journal.md`). In element-plus the local imports that led nowhere fell from 235 to 8, and in shadcn-svelte from 732 to 35, where the edges rose from 231 to 7,231.

What ascore does not see:

- A component used in a template without an import: Nuxt auto-imports, `unplugin-vue-components`, a component registered globally.
- Other aliases that a framework generates (`$app`, `astro:content`, `#imports`) and `kit.alias` or another `lib` directory set in `svelte.config.js`: such imports count as external.
- A `<script>` that plain HTML holds inside a component, such as one in `<svelte:head>` or in the sample code of a Vue custom block (`<docs>`), is read as a script of the component.
- A `---` at the start of a line inside the frontmatter of an Astro file ends it early.

## Python

Files: `.py`, `.pyi`.

The rules were checked on 59 merged pull requests whose titles say they remove an import cycle and on 25 that change only documentation or tests. The score of the second set never moved.

### Imports

- Every `import` and `from ... import ...` statement counts, also inside `try` blocks.
- An import inside a function is a lazy edge. A cycle that needs one costs half.
- An import under `if TYPE_CHECKING:` exists only at compile time.
- `from . import x` is an edge to the module `x`, or to the package's `__init__.py` when that file binds `x`. Otherwise it counts as unresolved.
- When a module calls `lazy_loader.attach_stub`, the imports of its stub are its own lazy imports.

### Packages

An `__init__.py` without code is not a file of the graph, and an import of it makes no edge.

An import of `a.b.c` also runs `a/__init__.py` and `a/b/__init__.py`. Such a *package edge* counts when ascore looks for cycles and for unreachable files, and nowhere else: nobody wrote it, so it is not in `edges`, fan-out, coupling or modularity.

- There is none when the importing file lies inside that package, because the package is running already.
- Stubs have none, because they do not run.
- An import of a compiled, excluded or missing module still has them, when the package belongs to the same project as the importing file.

### Stubs

A stub `b.pyi` beside its module `b.py` is not a file of the graph. A stub with no module beside it is a file like any other.

### Where modules are looked up

Modules are looked up under source roots: the scanned directory, its `src`, and the directories that each `pyproject.toml` names (`tool.setuptools.packages.find.where` and `tool.poetry.packages`).

When none of them has the module, a package that imports one of its own submodules by the full name (`import spack.config` inside `lib/spack/spack`) is also looked up from the directory above it, for its own files only. A package called like a standard library module is not, unless it is made of stubs.

An import may lead through a symbolic link to a directory of the tree. Nothing is read from an installed environment.

### Exports

A class is abstract when it derives from `ABC` or `Protocol` or has `metaclass=ABCMeta`. A name with a leading underscore is private and not an export, unless `__all__` lists it.

### What ascore does not see

- Dynamic imports (`importlib.import_module`, `__import__`) are not edges.
- Changes to `sys.path` at run time are not followed.
- Cython sources (`.pyx`, `.pxd`) are not read, and an import of one counts as unresolved.
- A file that is not UTF-8 is read in the encoding its first two lines declare. Without a known one, its foreign characters are replaced.
- A file whose expressions nest about two hundred thousand deep stops the scan.
- A virtual environment in a directory with another name than `venv` or a hidden one is scanned as code. Put it in `.gitignore` or in `exclude`.

## Rust

Files: `.rs`.

The rules were checked on 92 merged pull requests whose titles say they break a cycle between modules, and on 32 about documentation.

### Imports

- A path is an import, in a `use` or in code (`orders::total()`), also among the arguments of a macro call. A path in code that starts with a type (`Order::new`) is not, because the type has a `use` of its own or stands in the same file.
- `mod x;` is not an import. It places a file in the tree of modules, and it counts only when ascore looks for unreachable files.
- A path that leads through `pub use` is an edge to the file that declares the item, not to the file that passes it on. When the item comes from a library, the edge goes to the last file of the project on the way.
- Code for tests makes no edges, but what it uses counts as used. It is the code under `#[test]`, `#[tokio::test]` and the like, `#[cfg(test)]`, and `#[cfg(all(...))]` with `test` in it. Other `cfg` conditions are ignored.

### Files

- The files of a crate are found through its `mod` declarations, with `#[path]`, also inside a macro call such as `cfg_if!`. A crate finds another one of the repository when its `Cargo.toml` lists it as a dependency, also under another name.
- A file that holds nothing but `mod x;` lines is not a file of the graph, unless it is the root of a crate.
- A file that only test modules declare is a test.
- `tests.rs`, `*_test.rs`, `*_tests.rs` and `benches` are tests.

### Exports

Every item of the file with a `pub` of any kind is an export. A trait is an abstract one.

### What ascore does not see

- Modules and paths that a macro generates, and the code in `quote!`.
- A method call or a field access names no file, so a type that arrives only through one makes no edge.
- When a module has several files, each under its own `cfg`, a path to it makes an edge to the first of them.
- When a module and a function share a name, a path to it makes an edge to the module.
- A dependency on a published library is taken for a crate of the repository when both have one name and `Cargo.toml` gives no path.
- A file with a syntax error imports nothing.
- When a derive macro and a trait share a name, the edge goes to one of them.

### Cycles

The compiler allows files of one crate to import each other in a circle, and most large Rust projects have many that do. Compare a Rust project with its own past, not with a project in another language.

## Go

Files: `.go`. Generated files (`*.pb.go`, `*_gen.go`, `*.gen.go`, `zz_generated*.go`, `*_generated.go`), `testdata`, names that start with `_` and `*_test.go` are left out (the Go tool skips them too). The rules were checked on 86 merged pull requests whose titles say they remove a dependency between packages and on 42 about documentation. The score of the second set never moved. In the first set the score rose in 42 and fell in 25, less than the two to one that was asked for before measuring: 18 of the falls are 25 points or less, and the other seven break a dependency by adding a package or by moving code, which costs a small graph more than the removed import gives (`notes/calibration/go/results.md`). The edges between packages were compared with what `go list` reports in eight repositories (`notes/calibration/go/edges/results.md`): every edge of the reference was found, except those whose import stands only in generated files, which ascore leaves out.

### Imports

- Every import spec is an import: plain, grouped, aliased, dot and blank (`_`). `import "C"` is external.
- A node of the graph is a package, not a file: the files of a directory that declare the chosen package name (see below) are one node, shown as `dir/*.go` (`*.go` for the root). Where the report says "file", for Go it means a package. The count `source_files` of the report gives the files read. The patterns of `entries`, `packages` and `layers` in `ascore.toml` are matched against that path, so `cmd/**` names every package under `cmd`. A pattern that names one file, such as `cmd/app/main.go`, matches no package.
- An import names a package, which is a directory, and takes all of it. It makes one edge between two packages. A finding on an import names the file that holds it, with the line.
- The files of a directory that are not in its package stay nodes of their own: test files, a `package main` generator beside a real package, a file with no package clause, and every file of a directory where no package is chosen. They import, but nothing imports them.
- The files of a directory that declare the most common `package` name there are the package; on a tie the name of the directory wins. `main` is the package only when no file there declares another name, because a `main` package cannot be imported (a generator behind `//go:build ignore` does not take the package). A package whose name ends in `_test` is never the target, and a file named `*_test.go` is never a member of a package, even with `--include-tests`.
- Build constraints (`//go:build`, `_linux.go`) are ignored: every file counts. Two files behind different constraints may declare one name, which counts once.

### Modules

- The `module` line of each `go.mod` in the tree, or of a `vendor.mod` where there is no `go.mod` beside it (a project that has not moved to modules), gives the module path of its directory. An import path that equals a module path, or starts with it and a `/`, leads to the directory below that module. With nested modules the longest module path wins. When several `go.mod` files declare one module path, the importer's own module wins, then the shallowest directory, then path order.
- A file reads the `replace` directives of the nearest `go.mod` above it. `replace old => ./dir` and `=> ../dir` for a directory inside the tree lead `old` and everything under it to that directory. Other `replace` forms are ignored.
- Every `go.mod` of the tree counts, so a file may import any module of the tree by its module path. That is all `go.work` would add, so it is not read.
- An import that leads to a directory of the tree without a scanned Go file (a package of generated or test files only, a directory of data) counts as unresolved. The standard library, other modules and every import of a file with no module above it are external, unless the path of the root is inferred.
- A tree with neither `go.mod` nor `vendor.mod` at its root is code from before Go modules, which names its own packages by a full path such as `github.com/acme/app/pkg/x`. Each import of a file with no module above it votes: the longest tail of its path (cut at a `/`) that is a directory of the tree, outside `vendor`, shows the prefix before it. The prefix with most votes, at least three and at least half of all, is taken as the module path of the root; otherwise nothing is inferred.

### Exports

Every top-level type, function (not a method), constant and variable whose name starts with an upper-case letter is an export. A type whose definition is an `interface` is an abstract one.

### What ascore does not see

- Uses inside one package, which need no import. A package is one node, so they make no edge.
- A package that a `go.work` or a `replace` outside the tree supplies.
- Code behind a build constraint is read like any other.
- A file with a syntax error gives the imports and declarations that parsed before the error.

### Cycles

The Go compiler forbids import cycles between packages, so acyclicity is 1 for Go code that builds, and the score rests on the other sub-metrics.

## Adding a language

Only `src/lang/` knows a programming language. The graph, the eight sub-metrics, the report and `compare` work on files, directories and imports, and every language with modules has those.

A language is one module behind one interface. It names its file extensions and its default exclusions. It reads the imports and exported declarations of one file, and it resolves an import to a file of the tree. TypeScript's `import type` is the general notion of an import that exists only at compile time. A directory is the package in Go, Java and Python as well.

So adding a language is a new file in `src/lang/` and one line in the list of languages. Its rules are then checked on real pull requests before it is called supported. It also gets a line in `tools/speed/budgets.tsv`: a well-known repository pinned to a commit, and the time a scan of it may take.
