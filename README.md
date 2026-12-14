# ascore

[![ci](https://github.com/drew2a/ascore/actions/workflows/ci.yml/badge.svg)](https://github.com/drew2a/ascore/actions/workflows/ci.yml)
[![codeql](https://github.com/drew2a/ascore/actions/workflows/codeql.yml/badge.svg)](https://github.com/drew2a/ascore/actions/workflows/codeql.yml)
[![semgrep](https://github.com/drew2a/ascore/actions/workflows/semgrep.yml/badge.svg)](https://github.com/drew2a/ascore/actions/workflows/semgrep.yml)
[![release](https://img.shields.io/github/v/release/drew2a/ascore)](https://github.com/drew2a/ascore/releases/latest)
[![license: MIT](https://img.shields.io/github/license/drew2a/ascore)](LICENSE)

One number for the architecture quality of a code base. Fast, offline,
deterministic. It reads TypeScript and JavaScript today; the metrics do not
depend on the language, and [more can be added](#languages).

```console
$ ascore .
6412
```

The number is an integer from 0 to 10000, higher is better. It is computed
from the import graph of the code — which file depends on which — and says
nothing about style, formatting or lint. Its main use is a pull-request rule:
**a pull request may not lower the number by more than a margin**, and may
not add dependency cycles, grow existing ones or add boundary violations
(imports your `ascore.toml` forbids).

- **Fast.** A TypeScript monorepo of several thousand files is scored in
  well under a tenth of a second on a 4-core machine.
- **Offline and private.** ascore reads files and prints a number. It never
  opens a network connection: no telemetry, no update check, no crash
  reports. Nothing leaves the machine.
- **Deterministic.** The same tree gives the same number on every run and
  every machine. The output contains no timestamps, no paths outside the
  tree, nothing else that changes between runs.

## Install

Download the binary for your platform from the
[releases page](https://github.com/drew2a/ascore/releases). The Linux
binaries are fully static (musl), so they run on any distribution and any
glibc version, including Amazon Linux 2023.

```sh
curl -fsSL -o ascore https://github.com/drew2a/ascore/releases/latest/download/ascore-linux-x86_64
chmod +x ascore
```

Other assets: `ascore-linux-aarch64`, `ascore-macos-arm64`. Every release
carries a `SHA256SUMS` file; check a download with
`sha256sum --check --ignore-missing SHA256SUMS`.

Or build from source with a recent Rust:
`cargo install --git https://github.com/drew2a/ascore`.

## Use

```sh
ascore                 # score the current directory, print one number
ascore path/to/repo    # score another directory
ascore . --json        # the full breakdown: sub-metrics, counts, worst offenders
```

`ascore <dir>` exits 0 when the scan succeeds and 2 on an error such as a
missing directory.

**The number is for comparing, not for keeping.** It means something only
next to another number measured by the same ascore version: the base of a
pull request against its head, this week against last week measured again
today. Do not store it in the repository, a database or a dashboard as a
record: the next release may score the same tree differently, and a saved
number then says nothing. When a baseline is needed, check out the old
commit and measure it again; a scan takes a fraction of a second.

### The pull-request rule

```sh
ascore compare <base> <head>             # two directories
ascore compare base.json head.json       # or two reports written by --json
ascore compare <base> <head> --margin 40 --allow-new-cycles --allow-new-violations
```

```console
$ ascore compare ../main .
score: 6412 → 6398 (-14, margin 25)
cycles: 3 → 3
files in cycles: 11 → 11
boundary violations: 2 → 2
unused exports: 31 → 30, unreachable files: 4 → 4
ok
```

The `boundary violations` line appears when either side has boundary rules
(see [What the number means](#what-the-number-means)). When
the number went up, the lines under `new boundary violations:` name each
import that is in the head's list and not in the base's, as `  <from> → <to>
(<rule>)`. The `unused exports` line appears when either side measures dead
code (that needs `entries`); it only reports, and dead code never fails
`compare` by itself, it acts through the score.

When both sides are directories, `entries`, `packages` and `layers` are read
from the head's `ascore.toml` and applied to both sides; the base's own values
for these three keys are ignored, and if the head sets none of them, neither
side is measured on them. The reason: a pull request that introduces rules
would otherwise be compared against a base measured without them, and the
difference in the score would come from the new rules, not from the change to
the code. Measuring both sides by the same rules compares like with like.
Everything else in the base's `ascore.toml` (`exclude`, `include_tests`,
`default_excludes`) still comes from the base's own file. A side given as a
`--json` report is used as it is.

`compare` exits 1 when any of these holds, and 0 otherwise:

- the head scores **more than the margin below** the base;
- the head has **more dependency cycles** than the base;
- the head has **more files in dependency cycles** than the base: a cycle
  can get worse without a new one appearing, when a changed import pulls
  more files into an existing group;
- the head has **more boundary violations** than the base.

`--allow-new-cycles` switches the cycle rules off, `--allow-new-violations`
the last one. `compare.allow_new_violations = true` in the head's
`ascore.toml` does the same.

**The default margin is 25 points** (0.25 % of the scale). The reason: the
score is built so that an ordinary pull request — a few files, a few imports
— moves it by a handful of points at most (0 to 6 on the code bases it was
tried on, from a hundred files to a few thousand), while a real structural
step back — a new tangle, a file that starts importing half the code base, a
folder boundary dissolved — moves it by tens or hundreds. 25 sits between
the two: it lets normal work through without ever asking for an override and
still catches the second kind in a single pull request. A margin of 0 would
fail honest pull requests for noise. A slow slide of small drops is better
caught by comparing against a fixed older base from time to time.

### In GitHub Actions

[`examples/ascore-pr.yml`](examples/ascore-pr.yml) is the reference check:
copy it to `.github/workflows/ascore.yml`. On every pull request it
downloads a pinned ascore release, verifies its SHA-256, measures the base
branch and the pull request merged into it, and fails the check when
`compare` fails. The verdict appears in the run's summary.

Elsewhere, the same in four lines — compare clean trees, so that local
leftovers cannot matter:

```sh
mkdir base head
git archive "$BASE_SHA" | tar -x -C base
git archive "$HEAD_SHA" | tar -x -C head
ascore compare base head
```

### When ascore itself changes

A new ascore version may score the same tree differently: formulas get
better, a language is added, a resolution rule is fixed. Three rules keep
the pull-request check honest through that:

- **Measure both sides with the same binary, in the same run.** Never keep
  yesterday's number as the baseline. The reference workflow does this, so
  upgrading ascore is an ordinary pull request that changes the pinned
  version and checksum, and it cannot fail because of the upgrade.
- **Pin the version** (and its SHA-256) rather than downloading "latest",
  so the number changes only when you decide to upgrade.
- Every report carries a `score_version`. It goes up whenever a release
  changes the number any tree can get, and the release notes say so.
  `compare` refuses two reports with different `score_version`s instead of
  comparing numbers that do not mean the same thing.

## What is scanned

Files with the extensions `ts tsx mts cts js jsx mjs cjs`.

Skipped by default:

- everything the `.gitignore` files inside the scanned directory ignore, and
  hidden files and directories (`.next`, `.turbo`, …);
- dependencies, build output and generated code: `node_modules`,
  `bower_components`, `vendor`, `dist`, `build`, `out`, `coverage`,
  `*.min.js`, `*.generated.*`, `*.gen.*`, `__generated__`;
- tests: `*.test.*`, `*.spec.*`, `*.e2e.*`, `*.stories.*`, and the
  directories `__tests__`, `__mocks__`, `__fixtures__`, `__snapshots__`,
  `test`, `tests`, `e2e`, `cypress`, `playwright`, `fixtures`. Tests import
  the application on purpose; that says nothing about its architecture.
  They are still read for the names they import, so that an export only a
  test uses is not reported as unused; they are never counted or scored.

Options:

| Option | Effect |
| --- | --- |
| `--exclude <glob>` | Also skip paths matching the pattern. Repeatable. The syntax is that of `.gitignore`, relative to the scanned directory: `docs` skips every file or folder named `docs` at any depth, `/docs` only the one at the root, `legacy/**/*.js` the JavaScript files under `legacy`. |
| `--include-tests` | Scan the test files too. |
| `--no-default-excludes` | Drop the built-in lists above (`.gitignore` still applies). |
| `--timing` | Print the time of each phase to standard error. |

The same settings can live in an optional `ascore.toml` at the root of the
scanned directory; command-line options add to it.

```toml
exclude = ["docs", "legacy/**"]
include_tests = false
default_excludes = true

# Files nothing imports by design: the roots of the graph. Dead code is
# measured only when this is set.
entries = ["/src/main.tsx", "/worker/src/index.ts", "/bot/*.mjs"]

# Parts of the tree that may not be imported from outside themselves.
packages = ["/src", "/worker", "/bot"]

# Lowest first. A file may import its own layer or a lower one.
[[layers]]
name = "logic"
paths = ["/src/*.ts"]

[[layers]]
name = "components"
paths = ["/src/components"]

[compare]
margin = 25
allow_new_cycles = false
allow_new_violations = false
```

`entries`, `packages` and the `paths` of each layer use the same `.gitignore`
syntax as `exclude`, relative to the scanned directory. A pattern that does
not parse is an error (exit 2) that names it. There are no command-line
options for them. Without `entries` the dead-code metric is not measured and
the test files are not read at all, which makes the scan faster.

## What the number means

ascore builds a graph: a node per file, an edge per import of another
scanned file (`import`, `export … from`, `import()`, `require()`). Imports
of npm packages and Node built-ins are counted but are not edges.

The score is the weighted mean of eight sub-metrics, each between 0 and 1,
multiplied by 10000 and rounded. A sub-metric the tree gives nothing to
measure (for instance modularity when all files sit in one directory) is
left out and its weight shared among the others. A tree with no imports
between its files has no known flaw and scores 10000.

| Sub-metric | Weight | Question | Formula |
| --- | --- | --- | --- |
| `acyclicity` | 20 % | How much of the code is caught in dependency cycles? | `1 − sqrt(files in cycles / connected files)` |
| `modularity` | 16 % | Do imports stay inside modules more than chance would have it? | Newman's Q of the best cut of the folder tree into modules, divided by the best Q one module per directory allows |
| `coupling` | 16 % | How much of the code base does an average file drag along? | `1 − sqrt(propagation cost)` |
| `fan_out` | 12 % | Do a few files know too much? | `1 − (imports beyond 15 per file) / (all imports)` |
| `depth` | 8 % | How long is the longest dependency chain? | `min(1, 2·log2(n + 1) / longest chain)` |
| `main_sequence` | 8 % | Are the folders others depend on the abstract ones? | `1 − mean distance from the main sequence` |
| `boundaries` | 10 % | Do imports respect the packages and layers you declared? | `1 − sqrt(violating edges / edges)` |
| `dead_code` | 10 % | Is there code nothing uses? | `1 − (unused exports + unreachable files) / (exported names of non-entry files + files)` |

Definitions:

- An **edge** exists once per ordered pair of files, however many import
  statements connect them. It is *type-only* when every one of those imports
  is an `import type` / `export type`, or an import whose every name carries
  the modifier (`import { type A, type B } from`). An import that names
  nothing (`import "./setup"`) runs the module and is never type-only. A
  file importing itself is not an edge.
- **Connected files** (`n`) are files with at least one edge. Files with
  none (**orphans**: standalone scripts, framework entry points) are counted
  in the report but neither raise nor lower the score.
- **Cycles** are found on runtime edges only: a type-only import is erased
  by the compiler and cannot create a cycle at run time. A **cycle group**
  is a set of two or more files that all reach each other (a strongly
  connected component). The number of **cycles** the report shows, and
  `compare` guards, is the number of *independent* cycles: per group, its
  runtime edges minus its files plus one. That is how many imports have to
  go before the graph is acyclic. Unlike the number of groups, it goes up
  with every import that closes a new loop and never when a tangle is partly
  untangled.
- **Modularity**: a **module** is a directory, either together with
  everything below it or with only the files directly in it (its
  subdirectories are then cut into modules of their own). So a feature
  folder split into `components/` and `hooks/` can count as one module
  instead of three. With `m` edges, and for each module `c` the edges
  between its files `e_c`, leaving its files `out_c` and entering its files
  `in_c` (edges inside the module count in both),
  `Q = Σ_c (e_c/m − (out_c/m)·(in_c/m))`. Of all cuts of the directory tree
  the one with the highest `Q` counts; the report gives it as
  `modularity_q`. The metric is that `Q` divided by
  `1 − Σ_d (out_d/m)·(in_d/m)` taken over the single directories `d` — the
  best any cut could reach — and lies between 0 and 1. Joining folders is
  not free: the chance term `out·in` of a joined module grows faster than
  its parts', so one module around the whole code base has `Q = 0`, and two
  tangled folders joined into one still score low. A directory is the
  folder a file sits in directly. The metric is not measured when fewer
  than two directories have edges.
- **Propagation cost** is the share of the other connected files that an
  average connected file depends on, directly or through other files:
  the mean number of transitive dependencies, divided by `n − 1`. It is
  Lakos' cumulative component dependency (CCD) put on a 0–1 scale; the
  report also gives CCD, ACD and NCCD. The square root spreads out the range
  real code bases occupy (roughly 1 % to 30 %). Coupling and depth use all
  edges, type-only ones included, and are not measured with fewer than two
  connected files.
- **Fan-out** is the number of scanned files a file imports. A file over the
  budget of 15 is listed as a **god file**; only the imports over the budget
  count against the score.
- **Longest chain** is counted in steps: a file is one step, and so is a
  whole cycle group. What a cycle costs is measured by acyclicity and
  coupling; counting its files here too would charge the same tangle again.
  The price is that a cycle closed along a long chain shortens the chain.
  For the first cycle of a code base, acyclicity drops by more than depth
  gains and the score falls; a cycle that already exists and grows along
  the chain can raise the score. That is why `compare` fails on more
  cycles and on more files in cycles whatever the score does.
  `2·log2(n + 1)` — twice the height of a balanced tree of the same size —
  is free. `log2` is interpolated linearly between powers of two
  (`log2(6) = 2.5`).
- **Main sequence** (Robert C. Martin), with a directory as the package:
  instability `I = Ce / (Ca + Ce)`, where `Ce` is the number of the
  directory's files that import a file outside it and `Ca` the number of
  outside files that import into it; abstractness `A` is the share of the
  directory's exported declarations that are interfaces, type aliases or
  abstract classes (0 when it exports nothing); distance
  `D = |A + I − 1|`. The mean is weighted by the directories' file counts;
  directories with no edge in or out are left out, and the metric is not
  measured when fewer than two directories remain.
- **Boundary violation**: an edge (type-only ones included) that breaks a
  rule of `ascore.toml`. A file belongs to the first `packages` pattern that
  matches it and to the first layer one of whose `paths` matches it; it may
  belong to none. An edge is a violation when the imported file is in a
  package and the importer is not in that same package (an importer in no
  package counts as outside), rule text `crosses a package boundary`;
  otherwise, when both files are in a layer and the imported file's layer
  comes later in the list than the importer's, rule text
  `<importer layer> imports <imported layer>`. One edge is at most one
  violation. The metric is not measured without `packages` and `layers`, or
  when the graph has no edges.
- **Dead code** starts from the **entries**: the scanned files that match
  `entries` in `ascore.toml`. Without `entries` the metric is not measured,
  its weight goes to the other metrics, its counts stay 0, and the test
  files are not read. A file is **unreachable** when no entry reaches it along the
  edges; an entry is reachable. An exported name is **unused** when it is
  in a file that is not an entry, no import uses that name, and no import
  uses the file as a whole. Names: `default` for a default export;
  `export { a as b }` exports `b`; `export * from` adds none. An import uses
  the names it lists (`import { a as b }` uses `a`, a default import uses
  `default`), and uses the whole file when it is a namespace import
  (`import * as`), an import without names (`import "./x"`), `export * from`,
  `import()` or `require()`. The test files the default exclusions skip are
  read for what they import and for nothing else: the names they use count
  as used, but they are never files of the graph and change no other
  number. The metric is not measured when the denominator is 0.

`--json` prints each sub-metric, the counts (files, edges, cycles, god
files, longest chain, CCD/ACD/NCCD, raw Q, …) and the ten worst offenders of
each kind: the largest cycle groups with their files, the files with the
highest fan-out, fan-in and number of transitive dependencies, the longest
chain, and the directories farthest from the main sequence. The boundary
violations (importer, imported file, rule), the unused exports and the
unreachable files are listed too, up to 50 of each, sorted.

### Why the number is stable

Every sub-metric is a ratio over the whole graph, so one file or one import
changes it by about one part in the size of the code base. Nothing hangs on
a single maximum except the longest chain, which carries a small weight. The
repository's tests hold this on a generated code base of 300 files: a new
file, a new import, a deleted file or a new unused export moves the score by at most 10 points; a
whole new folder of files — one percent of that code base at once — by more,
but well inside the default margin; a file that starts importing 80 others,
or a cycle closed across the layers, by hundreds or thousands.

### Why it is the same everywhere

- Files are processed in parallel but indexed in path order; every list is
  sorted before it is used or printed.
- Only `.gitignore` files inside the scanned directory apply — not the
  user's global gitignore or `.git/info/exclude`, which differ per machine.
  They apply even without a `.git` directory, so a `git archive` tree and a
  checkout score the same.
- Imports are never resolved through `node_modules`, so installing
  dependencies does not change the number. Workspace packages are found by
  the `name` in the `package.json` files of the tree itself.
- The arithmetic uses only operations that IEEE 754 defines exactly
  (including a `log2` built from integer operations), so x86-64 and arm64
  agree to the last digit.

Scores are comparable only between runs of the same `score_version` (see
`--json`); `compare` refuses reports of different versions.

Score version 2 differs from version 1 in two sub-metrics: the longest chain
counts a cycle group as one step instead of all its files, and modularity
takes the best cut of the directory tree instead of one module per
directory. Both can only raise a score. A baseline report saved with version
1 has to be written again.

Score version 3 adds the `boundaries` and `dead_code` sub-metrics and moves
the weights to 20, 16, 16, 12, 8, 8, 10 and 10 %, in the order of the table.
It changes the score of every tree, and a report written by an older
version still loads, but `compare` refuses it because the versions differ.
Write the baseline again.

## Languages

TypeScript and JavaScript (`ts tsx mts cts js jsx mjs cjs`) are read today.

Nothing else in ascore knows a programming language. The graph, the eight
sub-metrics, the report and `compare` work on files, directories and
imports, which every language with modules has. A language is one module
behind one interface (`src/lang/`): it names its file extensions and its
default exclusions, reads the imports and exported declarations of one
file, and resolves an import to a file of the tree. TypeScript's `import
type` is the general notion of an import that exists only at compile time;
a directory is the package in Go, Java and Python as well.

Adding a language is therefore a new file in `src/lang/` and one line in the
list of languages; a mixed repository then gets one graph and one number.
The scores of existing code bases do not change when a language is added.

## Why this tooling

The speed target — a pull-request check nobody waits for — decides the
stack. What was considered, checked in December 2026:

| Tool | Role | Why chosen or not |
| --- | --- | --- |
| [`oxc_parser`](https://oxc.rs) | parse JS/TS/JSX | **Chosen.** The fastest *established* JS/TS parser available as a Rust library: in the [benchmark its authors maintain](https://github.com/oxc-project/bench-javascript-parser-written-in-rust), SWC takes about 2.7 times as long. It hands back the module record (imports, re-exports, dynamic imports, `import type`) directly, so no syntax tree has to be walked for ES modules. |
| [`oxc_resolver`](https://github.com/oxc-project/oxc-resolver) | specifier → file | **Chosen.** A Rust port of webpack's `enhanced-resolve` with the TypeScript parts built in: `tsconfig.json` `paths`, `extends` and project references, `package.json` `exports` / `imports`, index files, `.js` → `.ts` extension swaps. Used by oxlint and Rolldown. |
| [`ignore`](https://crates.io/crates/ignore) | walk the tree | **Chosen.** ripgrep's parallel directory walker; it implements `.gitignore` semantics exactly. |
| [`rayon`](https://crates.io/crates/rayon) | parallelism | **Chosen.** Parsing and resolving are independent per file; an order-preserving parallel map keeps the result deterministic. |
| [SWC Next](https://github.com/swc-project/swc-next) | parser | A rewrite of SWC that the same benchmark now shows ahead of oxc (oxc takes 1.2 to 1.55 times as long). Not chosen yet: it is at version 0.x and new, and parsing is about 40 ms of ascore's run on a large repository, so the gain would be some 10 ms. The parser sits behind the language interface; swapping it later touches one file. |
| SWC (`swc_ecma_parser`) | parser | Mature, but the slowest of the three, and resolution would still need a separate crate. |
| tree-sitter | parser | What multi-language tools such as sentrux use, and the likely choice here for languages without a faster dedicated Rust parser. For JS/TS it is slower than oxc and leaves import semantics and resolution to the caller. |
| dependency-cruiser, madge | whole tool | The reference for dependency rules in the JS world, but they run on Node and take many seconds on a large repository, and they report violations rather than one number. |
| `es-module-lexer` | import scanner | Very fast, but it does not read TypeScript and cannot tell an `import type`. |

Measured on a private TypeScript monorepo with several thousand files (a
Node backend, a Next.js frontend, scripts) on a 4-core Linux machine, the
static binary takes about 65 ms end to end: 7 ms to walk the tree, 40 ms to
parse, 16 ms to resolve, 2 ms for all graph metrics. `ascore --timing`
shows the same split for your code. The static Linux binaries use
[mimalloc](https://github.com/microsoft/mimalloc) because musl's own
allocator made the same run three times slower.

## Credits

The metrics are borrowed ideas; none of the code is.

- [dependency-cruiser](https://github.com/sverweij/dependency-cruiser):
  cycles and orphans as first-class findings, and the option to leave
  type-only imports out of cycle detection.
- Robert C. Martin, *Agile Software Development: Principles, Patterns, and
  Practices*: instability, abstractness and the distance from the main
  sequence.
- M. E. J. Newman, "Modularity and community structure in networks" (2006),
  and E. A. Leicht and M. E. J. Newman, "Community structure in directed
  networks" (2008): modularity Q.
- John Lakos, *Large-Scale C++ Software Design*: levelization, CCD, ACD and
  NCCD.
- A. MacCormack, J. Rusnak and C. Baldwin, "Exploring the structure of
  complex software designs" (2006): propagation cost.
- [sentrux](https://github.com/sentrux/sentrux): the idea of folding
  modularity, acyclicity, depth, equality and redundancy into one
  0–10000 score with a gate between two states. ascore shares the scale and
  the idea, not the formulas or any code, so the two numbers are not
  comparable.

## Limits

- JavaScript and TypeScript only for now (see [Languages](#languages)).
  Vue, Svelte and Astro single-file components are not read.
- An import of a value that the code uses only as a type is a runtime
  import to ascore unless it is written `import type` (telling the two apart
  needs type analysis, which costs more than the whole scan).
- Imports with a computed specifier (`require(name)`) are not edges.
- A `tsconfig.json` that `extends` a configuration from an npm package
  cannot be followed without `node_modules`. `paths` that point into
  `node_modules` resolve to nothing scanned.
- Function-level measures (complexity, duplication) are out of scope, and
  so is dead code inside a file: ascore measures structure between files.
  Dead code is read between files only, from names that imports use; a name
  used only through a computed access (`ns[name]`) or from a language
  ascore does not read looks unused. Dead code is measured only when
  `entries` lists the real entries of the code base; without it, no file is
  judged unreachable or unused.
- The main-sequence metric was designed for object-oriented packages. A
  folder of plain utility functions is "stable and concrete" and scores
  badly on it even when it is harmless, which is why its weight is small.
- Above 40,000 dependency groups the transitive-dependency count is taken
  from an evenly spaced sample of 2,000 files instead of all of them
  (still deterministic).

## Releases

A release is cut by a pull request that changes `version` in `Cargo.toml`.
When it is merged into `main`, the release workflow builds the binaries,
creates the tag and publishes them. A merge that leaves the version alone
releases nothing.

What ascore promises its users is the number, the command line, the exit
codes and the shape of the `--json` report. The version says which of them
changed:

| Change | Before 1.0 | From 1.0 |
| --- | --- | --- |
| `score_version` goes up, or an option, an exit code or a report field is removed or changes its meaning | minor (0.2.0 → 0.3.0) | major |
| A new option, language or report field; existing trees keep their numbers | patch | minor |
| A fix or a speed-up that changes no number and no interface | patch | patch |

## License

MIT — see [LICENSE](LICENSE).
