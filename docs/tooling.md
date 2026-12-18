# Why this tooling

The speed target decides the stack: a pull-request check that nobody waits
for. This is what was considered, as checked in December 2026:

| Tool | Role | Why chosen or not |
| --- | --- | --- |
| [`oxc_parser`](https://oxc.rs) | parse JS/TS/JSX | Chosen. It is the fastest *established* JS/TS parser available as a Rust library. In the [benchmark its authors maintain](https://github.com/oxc-project/bench-javascript-parser-written-in-rust), SWC takes about 2.7 times as long. It hands back the module record (imports, re-exports, dynamic imports, `import type`) directly, so no syntax tree has to be walked for ES modules. |
| [`oxc_resolver`](https://github.com/oxc-project/oxc-resolver) | specifier → file | Chosen. It is a Rust port of webpack's `enhanced-resolve` with the TypeScript parts built in: `tsconfig.json` `paths`, `extends` and project references, `package.json` `exports` / `imports`, index files, `.js` → `.ts` extension swaps. oxlint and Rolldown use it. |
| [`ruff_python_parser`](https://github.com/astral-sh/ruff) | parse Python | Chosen. It parsed the 1,784 files of the Python 3.12 standard library in 162 ms on one thread. tree-sitter-python took 2,000 ms and rustpython-parser 583 ms, and rustpython-parser also rejected valid Python 3.12 f-strings. The cost is a git dependency, because ruff's crates are not on crates.io, and 1.3 MB of binary. |
| [`syn`](https://github.com/dtolnay/syn) | parse Rust | Chosen. On ruff, rust-analyzer, tokio and bevy it took about two thirds of the time of tree-sitter-rust and added 0.46 MB to the binary against 1.21 MB. rust-analyzer's own parser, `ra_ap_syntax`, is slightly faster and reads on after a syntax error, but its interface changes with every release, and its newest version asks for a newer compiler than ascore is built with. |
| [`ignore`](https://crates.io/crates/ignore) | walk the tree | Chosen. It is ripgrep's parallel directory walker, and it implements `.gitignore` semantics exactly. |
| [`rayon`](https://crates.io/crates/rayon) | parallelism | Chosen. Parsing and resolving are independent per file, and an order-preserving parallel map keeps the result deterministic. |
| [`petgraph`](https://crates.io/crates/petgraph) | the imports that close a cycle | Chosen, for `ascore findings` only. The smallest set of imports that breaks every cycle is too slow to find exactly, and `petgraph` has the known fast approximation of Eades, Lin and Smyth. |
| [SWC Next](https://github.com/swc-project/swc-next) | parser | A rewrite of SWC that the same benchmark now shows ahead of oxc: oxc takes 1.2 to 1.55 times as long. It is not chosen yet. It is new and at version 0.x. Parsing is about 40 ms of ascore's run on a large repository, so the gain would be some 10 ms. The parser sits behind the language interface, and swapping it later touches one file. |
| SWC (`swc_ecma_parser`) | parser | Mature, but the slowest of the three, and resolution would still need a separate crate. |
| tree-sitter | parser | Multi-language tools such as sentrux use it. It is the likely choice here for languages that have no faster dedicated Rust parser. For JS/TS it is slower than oxc and leaves import semantics and resolution to the caller. |
| dependency-cruiser, madge | whole tool | They are the reference for dependency rules in the JS world. But they run on Node and take many seconds on a large repository, and they report violations and not one number. |
| `es-module-lexer` | import scanner | Very fast, but it does not read TypeScript and cannot tell an `import type`. |

The measurement was made on a private TypeScript monorepo with several
thousand files: a Node backend, a Next.js frontend and scripts. On a 4-core
Linux machine the static binary takes about 65 ms end to end. That is 7 ms
to walk the tree, 40 ms to parse, 16 ms to resolve and 2 ms for all graph
metrics. `ascore --timing` shows the same split for your code. The static
Linux binaries use [mimalloc](https://github.com/microsoft/mimalloc),
because musl's own allocator made the same run three times slower.

## The speed budget

It is fast. A TypeScript monorepo of several thousand files is scored in
well under a tenth of a second on a 4-core machine. Every pull request to
ascore is timed on a GitHub runner, and it fails when a scan is over
[its budget](../tools/speed/budgets.tsv): 2,250 ms for microsoft/vscode, which
has 10,409 files and takes 540 to 900 ms there, and 220 ms for django/django,
which takes 49 to 91 ms, and 1,350 ms for rust-lang/rust-analyzer, which takes
about 450 ms, and 4,500 ms for kubernetes/kubernetes, which has 8,075 Go files
in 2,780 packages and takes 1,400 to 1,700 ms.
