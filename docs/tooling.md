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
| dependency-cruiser, madge | whole tool | They are the reference for dependency rules in the JS world. But they run on Node and took 52 and 110 seconds on microsoft/vscode, where ascore took 0.35 ([the measurement](#beside-similar-tools)), and they report violations and not one number. |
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

## Beside similar tools

On 21 December 2026 ascore was timed beside fifteen of the tools in
[`notes/similar-tools.md`](../notes/similar-tools.md), on the four
repositories of the speed budget at the same commits. On microsoft/vscode
ascore took 0.35 seconds. The next tool took 4.2 seconds and
dependency-cruiser took 110.

The times below are from one laptop: an Apple M3 with 8 cores and 16 GB of
memory, macOS 27.3. Anyone can repeat them with the two commands at the end
of this section.

Read the numbers with three things in mind:

- The tools do different work. fallow and codeint also look for dead
  code and duplication in their seconds, and ascore does not. The third
  column says what each run did. Where a tool can do the import graph or the
  cycle check alone, that run is timed too, and its row says "graph".
- They read different files. ascore leaves test files out unless it is
  told `--include-tests`, and most of the others read them. So ascore is
  timed both ways, and the ratio in each row is to ascore with tests. For Go
  ascore counts packages, not files: Kubernetes has 2,783 without tests.
- A laptop is not a runner. These times are for comparing the tools with
  each other. The budget above is measured on GitHub's runners, where ascore
  takes up to three times as long.

How it was measured:

- [hyperfine](https://github.com/sharkdp/hyperfine) 2.0.0 ran each command
  from start to exit, with no shell. Installing and cloning do not count.
- The number of runs was set before the measurement, from one trial run:
  20 runs after 3 warm-up runs when the trial took under 2 seconds, 10 runs
  after 1 warm-up under 30 seconds, and 5 runs with no warm-up above that.
- A run was limited to 600 seconds. No tool passed the limit.
- Every tool ran with its default settings on the source tree as cloned,
  with no `node_modules`. The settings that had to change are in the last
  column of the [results](../tools/speed/compare/results/2026-12-21-apple-m3.tsv):
  madge needs `--extensions ts,js` to read TypeScript, dependency-cruiser
  needs `--no-config` and a `typescript` package beside it, and skott needs
  `--displayMode=raw` or it opens a browser.
- Only fallow keeps a cache by default. It is timed with the cache deleted
  before every run and with the cache warm.
- Peak memory is the largest resident set of any run.
- A repository had to be unchanged after each tool, and what a tool wrote
  into it was deleted before the next run.

### microsoft/vscode, TypeScript

| Tool | Run | What it does in that time | Files read | Median | Fastest to slowest | Times ascore with tests | Peak memory |
| --- | --- | --- | --- | --- | --- | --- | --- |
| ascore 0.10.0 | full | import graph, cycles, score | 10,523 | 347 ms | 341 ms to 360 ms, 20 runs | 0.6 | 172 MB |
| ascore 0.10.0 | full, with tests | import graph, cycles, score | 15,865 | 568 ms | 553 ms to 585 ms, 20 runs | 1.0 | 313 MB |
| fallow 3.59.1 | graph | import cycles, boundaries | 16,482 | 4.2 s | 4.2 s to 4.3 s, 10 runs | 7.5 | 2.5 GB |
| fallow 3.59.1 | full, warm cache | dead code, duplication, complexity, cycles | 16,482 | 5.1 s | 5.0 s to 5.2 s, 10 runs | 9.1 | 5.6 GB |
| codeint 0.14.0 | full | erosion, complexity, duplication, cycles, unused exports | 16,823 | 6.0 s | 6.0 s to 6.1 s, 10 runs | 11 | 5.2 GB |
| knip 6.57.0 | graph | import cycles only | not reported | 7.3 s | 7.3 s to 7.4 s, 10 runs | 13 | 1.7 GB |
| fallow 3.59.1 | full, cold cache | dead code, duplication, complexity, cycles | 16,482 | 7.3 s | 7.2 s to 7.4 s, 10 runs | 13 | 5.3 GB |
| knip 6.57.0 | full | dead code, unused dependencies, cycles | not reported | 7.5 s | 7.5 s to 7.7 s, 10 runs | 13 | 1.5 GB |
| deslop-please 0.3.0 | full | seven structure lints: cycles, tangles, size, interfaces | 7,379 | 11.6 s | 11.2 s to 12.1 s, 10 runs | 20 | 3.6 GB |
| sentrux 0.5.7 | full | import, call and inheritance graphs, quality score | 20,929 | 12.8 s | 12.5 s to 13.2 s, 10 runs | 23 | 1.0 GB |
| smackdebt 0.4.1 | full | function complexity, dependency cycles, hotspots | 16,450 | 15.1 s | 14.8 s to 15.7 s, 10 runs | 27 | 898 MB |
| architect 10.0.0 | full | import graph, layers, anti-patterns, score, refactoring plan | 17,556 | 48.7 s | 48.4 s to 50.4 s, 5 runs | 86 | 8.3 GB |
| madge 8.0.0 | full | import graph as JSON | 16,690 | 52.3 s | 50.9 s to 52.9 s, 5 runs | 92 | 1.4 GB |
| madge 8.0.0 | graph | import graph and a cycle list | 16,690 | 53.7 s | 52.8 s to 53.9 s, 5 runs | 95 | 1.5 GB |
| trellis 96472022 | full | complexity, duplication, import cycles, one index | 10,211 | 67.2 s | 56.9 s to 86.2 s, 5 runs | 118 | 9.8 GB |
| unknot 0.2.1 | full, 24 GB heap | architecture lint: cycles, tangles, size and interface rules | 9,847 | 95.3 s | 94.3 s to 95.6 s, 5 runs | 168 | 7.4 GB |
| skott 0.35.12 | full | import graph and a cycle yes/no | 15,615 | 99.0 s | 98.1 s to 99.6 s, 5 runs | 174 | 1.8 GB |
| dependency-cruiser 18.9.1 | full | import graph; no rules, so no cycle check | 17,650 | 110 s | 107 s to 113 s, 5 runs | 193 | 2.7 GB |
| dependency-cruiser 18.9.1 | graph | import graph and a cycle check (one rule) | 17,650 | 114 s | 112 s to 118 s, 5 runs | 200 | 2.7 GB |
| unknot 0.2.1 | full | architecture lint: cycles, tangles, size and interface rules | | ran out of memory | | | |
| unknot 0.2.1 | graph | import and module cycles only | | ran out of memory | | | |

### django/django, Python

| Tool | Run | What it does in that time | Files read | Median | Fastest to slowest | Times ascore with tests | Peak memory |
| --- | --- | --- | --- | --- | --- | --- | --- |
| ascore 0.10.0 | full | import graph, cycles, score | 791 | 55 ms | 51 ms to 57 ms, 20 runs | 0.6 | 29 MB |
| ascore 0.10.0 | full, with tests | import graph, cycles, score | 2,397 | 94 ms | 92 ms to 136 ms, 20 runs | 1.0 | 51 MB |
| codeint 0.14.0 | full | erosion, complexity, duplication, cycles, unused exports | 3,095 | 463 ms | 458 ms to 471 ms, 20 runs | 4.9 | 306 MB |
| pyscn 1.34.0 | graph | dependency graph and cycles | 866 | 767 ms | 760 ms to 896 ms, 20 runs | 8.2 | 656 MB |
| smackdebt 0.4.1 | full | function complexity, dependency cycles, hotspots | 2,988 | 975 ms | 946 ms to 1.0 s, 20 runs | 10 | 83 MB |
| sentrux 0.5.7 | full | import, call and inheritance graphs, quality score | 6,998 | 1.9 s | 1.9 s to 1.9 s, 10 runs | 20 | 237 MB |
| deslop-please 0.3.0 | full | seven structure lints: cycles, tangles, size, interfaces | 3,052 | 2.3 s | 2.2 s to 2.3 s, 10 runs | 24 | 865 MB |
| pyscn 1.34.0 | full | complexity, dead code, duplication, coupling, dependency graph | 866 | 3.1 s | 3.1 s to 3.2 s, 10 runs | 33 | 1.3 GB |
| architect 10.0.0 | full | import graph, layers, anti-patterns, score, refactoring plan | 3,127 | 3.8 s | 3.8 s to 3.9 s, 10 runs | 41 | 797 MB |
| archy 0.67.1 | graph | import cycles | not reported | 5.6 s | 5.6 s to 5.7 s, 10 runs | 60 | 223 MB |
| archy 0.67.1 | full | import and call graph, one score with complexity | 2,942 | 9.9 s | 9.6 s to 10.0 s, 10 runs | 105 | 226 MB |

### rust-lang/rust-analyzer, Rust

| Tool | Run | What it does in that time | Files read | Median | Fastest to slowest | Times ascore with tests | Peak memory |
| --- | --- | --- | --- | --- | --- | --- | --- |
| ascore 0.10.0 | full | import graph, cycles, score | 1,428 | 132 ms | 126 ms to 140 ms, 20 runs | 1.0 | 131 MB |
| ascore 0.10.0 | full, with tests | import graph, cycles, score | 1,549 | 137 ms | 132 ms to 148 ms, 20 runs | 1.0 | 146 MB |
| codeint 0.14.0 | full | erosion, complexity, duplication, cycles, unused exports | 1,292 | 524 ms | 509 ms to 556 ms, 20 runs | 3.8 | 421 MB |
| smackdebt 0.4.1 | full | function complexity, dependency cycles, hotspots | 1,555 | 1.3 s | 1.2 s to 1.3 s, 20 runs | 9.4 | 97 MB |
| sentrux 0.5.7 | full | import, call and inheritance graphs, quality score | 2,398 | 1.6 s | 1.5 s to 1.7 s, 20 runs | 11 | 237 MB |
| cargo-modules 0.27.0 | one crate | module and item graph of the crate hir-def | not reported | 2.2 s | 2.1 s to 2.2 s, 10 runs | 16 | 599 MB |
| architect 10.0.0 | full | import graph, layers, anti-patterns, score, refactoring plan | 1,565 | 2.3 s | 2.3 s to 2.3 s, 10 runs | 17 | 573 MB |
| deslop-please 0.3.0 | full | seven structure lints: cycles, tangles, size, interfaces | 944 | 2.7 s | 2.5 s to 2.7 s, 10 runs | 20 | 870 MB |

### kubernetes/kubernetes, Go

| Tool | Run | What it does in that time | Files read | Median | Fastest to slowest | Times ascore with tests | Peak memory |
| --- | --- | --- | --- | --- | --- | --- | --- |
| ascore 0.10.0 | full | import graph, cycles, score | 2,783 | 551 ms | 536 ms to 597 ms, 20 runs | 0.3 | 76 MB |
| ascore 0.10.0 | full, with tests | import graph, cycles, score | 6,509 | 1.7 s | 1.6 s to 2.1 s, 20 runs | 1.0 | 114 MB |
| codeint 0.14.0 | full | erosion, complexity, duplication, cycles, unused exports | 18,693 | 8.1 s | 8.0 s to 8.6 s, 10 runs | 4.9 | 3.5 GB |
| deslop-please 0.3.0 | full | seven structure lints: cycles, tangles, size, interfaces | 13,595 | 9.7 s | 9.5 s to 11.0 s, 10 runs | 5.9 | 6.2 GB |
| smackdebt 0.4.1 | full | function complexity, dependency cycles, hotspots | 13,991 | 10.4 s | 10.2 s to 10.6 s, 10 runs | 6.3 | 380 MB |
| sentrux 0.5.7 | full | import, call and inheritance graphs, quality score | 32,082 | 10.9 s | 10.2 s to 11.8 s, 10 runs | 6.6 | 695 MB |
| architect 10.0.0 | full | import graph, layers, anti-patterns, score, refactoring plan | 26,297 | 42.8 s | 42.3 s to 44.9 s, 5 runs | 26 | 5.4 GB |

unknot ran out of memory on vscode with Node's default heap, in its full run
and in its cycle check. With the heap raised to 24 GB it finished. trellis
gave up its duplication check on vscode, because the tree is over its budget
of tokens, and marked its own result incomplete. cargo-modules reads one
crate at a time, so its row is one crate of the workspace, `hir-def`.
knip, `archy cycles` and cargo-modules do not say how many files they read.

Three tools of the list were not timed. desloppify needs a language model.
archkeel checks a contract that somebody must write first, and the draft it
generates checks nothing. The tools that only check rules you write are left
out for the same reason, except dependency-cruiser.

To repeat the measurement, with git, gh, Node 22, uv, cargo, hyperfine and
Homebrew's `openssl@3` on a Mac with Apple Silicon:

```sh
tools/speed/compare/install.sh /tmp/tools
tools/speed/compare/compare.py target/release/ascore /tmp/tools /tmp/work
```

The first command installs every tool at the version of the table, each in
its own folder. The second takes about two hours and writes
`/tmp/work/results.tsv`. The commands it runs are in
[`tools.toml`](../tools/speed/compare/tools.toml).
