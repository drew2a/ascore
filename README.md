# ascore

[![ci](https://github.com/drew2a/ascore/actions/workflows/ci.yml/badge.svg)](https://github.com/drew2a/ascore/actions/workflows/ci.yml)
[![codeql](https://github.com/drew2a/ascore/actions/workflows/codeql.yml/badge.svg)](https://github.com/drew2a/ascore/actions/workflows/codeql.yml)
[![semgrep](https://github.com/drew2a/ascore/actions/workflows/semgrep.yml/badge.svg)](https://github.com/drew2a/ascore/actions/workflows/semgrep.yml)
[![release](https://img.shields.io/github/v/release/drew2a/ascore)](https://github.com/drew2a/ascore/releases/latest)
[![license: MIT](https://img.shields.io/github/license/drew2a/ascore)](LICENSE)

ascore gives one number for the architecture of a code base. It is fast, it
works offline, and it gives the same answer every time. Today it reads
TypeScript, JavaScript and Python. The metrics do not depend on the language, and
[more languages can be added](#languages).

What comes next is in the [roadmap](ROADMAP.md).

```console
$ ascore .
6412
```

The number is an integer from 0 to 10000, and higher is better. It comes
from the import graph of the code, which records which file depends on
which. It says nothing about style, formatting or lint.

Its main use is a rule for pull requests. A pull request may not lower the
number by more than a margin. It may not add dependency cycles or grow the
ones that exist. It may not add boundary violations, which are imports that
your `ascore.toml` forbids.

It is fast. A TypeScript monorepo of several thousand files is scored in
well under a tenth of a second on a 4-core machine.

It is offline and private. ascore reads files and prints a number. It never
opens a network connection. There is no telemetry, no update check and no
crash report, and nothing leaves the machine.

It is deterministic. The same tree gives the same number on every run and
on every machine. The output holds no timestamps, no paths outside the tree
and nothing else that changes between runs.

## Install

Download the binary for your platform from the
[releases page](https://github.com/drew2a/ascore/releases). The Linux
binaries are static and built with musl, so they run on any distribution
and any glibc version. Amazon Linux 2023 is one of them.

```sh
curl -fsSL -o ascore https://github.com/drew2a/ascore/releases/latest/download/ascore-linux-x86_64
chmod +x ascore
```

The other assets are `ascore-linux-aarch64` and `ascore-macos-arm64`. Every
release carries a `SHA256SUMS` file. Check a download with
`sha256sum --check --ignore-missing SHA256SUMS`.

You can also build from source with a recent Rust:
`cargo install --git https://github.com/drew2a/ascore`.

There is a Docker image too, for `linux/amd64` and `linux/arm64`. It holds
the same static binary and nothing else:

```sh
docker run --rm -v "$PWD:/src:ro" ghcr.io/drew2a/ascore /src
```

Add a tag such as `:0.4.0` to pin a version.

## Use

```sh
ascore                 # score the current directory, print one number
ascore path/to/repo    # score another directory
ascore . --json        # the full breakdown: sub-metrics, counts, worst offenders
```

`ascore <dir>` exits 0 when the scan succeeds. It exits 2 on an error, such
as a missing directory.

The number is for comparing, not for keeping. It means something only next
to another number measured by the same ascore version. That is the base of a
pull request against its head, or this week against last week measured again
today. Do not store it as a record in the repository, a database or a
dashboard. The next release may score the same tree differently, and a saved
number then says nothing. When you need a baseline, check out the old commit
and measure it again. A scan takes a fraction of a second.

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
(see [What the number means](#what-the-number-means)). When the number went
up, the lines under `new boundary violations:` name each import that is in
the head's list and not in the base's, as `  <from> → <to> (<rule>)`.

The `unused exports` line appears when either side measures dead code, and
that needs `entries`. The line only reports. Dead code never fails `compare`
by itself. It acts through the score.

When both sides are directories, `entries`, `packages` and `layers` are read
from the head's `ascore.toml` and applied to both sides. The base's own
values for these three keys are ignored. If the head sets none of them,
neither side is measured on them. Here is the reason. A pull request that
introduces rules would otherwise be compared against a base measured without
them, and the difference in the score would come from the new rules and not
from the change to the code. Measuring both sides by the same rules compares
like with like. Everything else in the base's `ascore.toml` (`exclude`,
`include_tests`, `default_excludes`) still comes from the base's own file. A
side given as a `--json` report is used as it is.

`compare` exits 1 when any of these is true, and 0 otherwise:

- the head scores more than the margin below the base;
- the head has more dependency cycles than the base;
- the head has more files in dependency cycles than the base. A cycle can
  get worse without a new one appearing, when a changed import pulls more
  files into an existing group;
- the head has more boundary violations than the base.

`--allow-new-cycles` turns the cycle rules off, and `--allow-new-violations`
turns the last one off. `compare.allow_new_violations = true` in the head's
`ascore.toml` does the same.

The default margin is 25 points, which is 0.25 % of the scale. The score is
built so that an ordinary pull request, with a few files and a few imports,
moves it by a handful of points at most. On the code bases it was tried on,
from a hundred files to a few thousand, the move was 0 to 6 points. A real
structural step back moves it by tens or hundreds. That is a new tangle, or
a file that starts importing half the code base, or a folder boundary that
dissolves.

25 sits between the two. It lets normal work through and never asks for an
override, and it still catches the second kind in a single pull request. A
margin of 0 would fail honest pull requests for noise. A slow slide of small
drops is a different problem. Catch it by comparing against a fixed older
base from time to time.

### In GitHub Actions

The check is one step after the checkout:

```yaml
- uses: actions/checkout@v4
  with:
    fetch-depth: 2
- uses: drew2a/ascore@v0.4.0
```

[`examples/ascore-pr.yml`](examples/ascore-pr.yml) is the whole workflow.
Copy it to `.github/workflows/ascore.yml`. On every pull request the action
downloads the ascore release of its own version and verifies its SHA-256.
The sums are written in the action's own commit, in `action.lock`. Then it
measures the base branch and the pull request merged into it, and it fails
the check when `compare` fails. The verdict appears in the summary of the
run. The download is the only network call.

The action takes three inputs, and none is required. `margin` and
`allow-new-cycles` override the pull request's `ascore.toml`. `directory`
scores one directory of the repository and not all of it.

It runs on the Linux runners, x86-64 and ARM, and on the macOS ARM runners.
On `ubuntu-latest` the step adds about half a second to a job: 0.5 s
measured on this repository, of which the comparison itself took 0.06 s and
the download most of the rest.

### In any other CI

Anywhere else the same takes four lines. Compare clean trees, so that local
leftovers cannot matter:

```sh
mkdir base head
git archive "$BASE_SHA" | tar -x -C base
git archive "$HEAD_SHA" | tar -x -C head
ascore compare base head
```

Where a job runs containers more easily than it downloads binaries, the
Docker image replaces the last line:

```sh
docker run --rm --network none -v "$PWD:/src:ro" ghcr.io/drew2a/ascore:0.4.0 compare /src/base /src/head
```

The image is 3.9 MB for one architecture, so the job pays for one small pull
and for the start of a container.

### When ascore itself changes

A new ascore version may score the same tree differently. Formulas get
better, a language is added, a resolution rule is fixed. Three rules keep
the pull-request check honest through that:

1. Measure both sides with the same binary, in the same run. Never keep
   yesterday's number as the baseline. The reference workflow follows this
   rule. So upgrading ascore is an ordinary pull request that changes the
   version of the action, and it cannot fail because of the upgrade.
2. Pin the version, and do not run "latest". The action at one tag always
   runs the ascore of that tag and checks its SHA-256. Then the number
   changes only when you decide to upgrade.
3. Every report carries a `score_version`. It goes up whenever a release
   changes the number any tree can get, and the release notes say so.
   `compare` refuses two reports with different `score_version`s. It will
   not compare numbers that do not mean the same thing.

## What is scanned

ascore scans files with the extensions `ts tsx mts cts js jsx mjs cjs py pyi`.

It skips these by default:

- everything the `.gitignore` files inside the scanned directory ignore, and
  hidden files and directories (`.next`, `.turbo`, …);
- dependencies, build output and generated code: `node_modules`,
  `bower_components`, `vendor`, `dist`, `build`, `out`, `coverage`,
  `*.min.js`, `*.generated.*`, `*.gen.*`, `__generated__`, and for Python
  `site-packages`, `__pycache__`, `venv`, `*_pb2.py`, `*_pb2_grpc.py`,
  `*_pb2.pyi`;
- tests: `*.test.*`, `*.spec.*`, `*.e2e.*`, `*.stories.*`, and the
  directories `__tests__`, `__mocks__`, `__fixtures__`, `__snapshots__`,
  `test`, `tests`, `e2e`, `cypress`, `playwright`, `fixtures`, and for
  Python `test_*.py`, `*_test.py`, `conftest.py`. Tests import
  the application on purpose, and that says nothing about its architecture.
  They are still read for the names they import, so that an export only a
  test uses is not reported as unused. They are never counted or scored.

Options:

| Option | Effect |
| --- | --- |
| `--exclude <glob>` | Also skip paths that match the pattern. It can be given more than once. The syntax is that of `.gitignore`, relative to the scanned directory. `docs` skips every file or folder named `docs` at any depth, `/docs` skips only the one at the root, and `legacy/**/*.js` skips the JavaScript files under `legacy`. |
| `--include-tests` | Scan the test files too. |
| `--no-default-excludes` | Drop the built-in lists above. `.gitignore` still applies. |
| `--timing` | Print the time of each phase to standard error. |

The same settings can live in an `ascore.toml` at the root of the scanned
directory. The file is optional, and command-line options add to it.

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
not parse is an error that names it, with exit 2. There are no command-line
options for them. Without `entries` the dead-code metric is not measured and
the test files are not read at all, and that makes the scan faster.

## What the number means

ascore builds a graph. Every file is a node, and every import of another
scanned file is an edge (`import`, `export … from`, `import()`,
`require()`). Imports of npm packages and Node built-ins are counted, but
they are not edges.

The score is the weighted mean of seven sub-metrics. The report lists an
eighth, `depth`, for information. It has no weight. Each sub-metric lies
between 0 and 1, and the mean is multiplied by 10000 and rounded. Sometimes a
tree gives a sub-metric nothing to measure, as with modularity when all
files sit in one directory. That sub-metric is left out and its weight is
shared among the others.

A tree in which fewer than half of the files import or are imported by
another scanned file is not measured. Its `score` is `null` in the JSON, and
plain `ascore` prints `not measured` and says why on standard error. The
sub-metrics and counts are still reported. A tree with no imports between its
files is the extreme case. The reason is that the absence of imports is
absence of information, not of flaws. TypeScript's own compiler, before it
moved from namespaces to modules, had 20 connected files out of 658 and
still got a high score for the whole compiler. `compare` skips the score
rule when either side is not measured. The rules on cycles and boundaries
still apply.

| Sub-metric | Weight | Question | Formula |
| --- | --- | --- | --- |
| `acyclicity` | 22 % | How much of the code is caught in dependency cycles? | the mean of `1 − sqrt(files in cycles / connected files)` over value edges, and the same over value edges plus lazy and unmarked type edges |
| `modularity` | 17 % | Do imports stay inside modules more than chance would have it? | Newman's Q of the best cut of the folder tree into modules, divided by the best Q one module per directory allows |
| `coupling` | 17 % | How much of the code base does an average file drag along? | `1 − sqrt(propagation cost)` |
| `fan_out` | 13 % | Do a few files know too much? | `1 − (imports beyond 15 per file) / (all imports)` |
| `depth` | 0 % (reported only) | How long is the longest dependency chain? | `min(1, 2·log2(n + 1) / longest chain)` |
| `main_sequence` | 9 % (Python files: 0 %) | Are the folders others depend on the abstract ones? | `1 − mean distance from the main sequence` |
| `boundaries` | 11 % | Do imports respect the packages and layers you declared? | `1 − sqrt(violating edges / edges)` |
| `dead_code` | 11 % | Is there code nothing uses? | `1 − (unused exports + unreachable files) / (exported names of non-entry files + files)` |

Definitions:

- There is one **edge** per ordered pair of files, however many import
  statements connect them. An edge has one of four kinds. A *marked type
  edge* is written as `import type` / `export type`, or as an import whose
  every name carries the modifier (`import { type A, type B } from`). An
  *unmarked type edge* is not written that way, but in a TypeScript file no
  name it brings in is used as a value, so the compiler erases it. A *lazy
  edge* is a Python import inside a function, which runs when the function is
  called and not when the file is loaded. Every other edge is a *value edge*. When several imports join the same two
  files, the strongest kind wins: value over lazy over unmarked over marked. A name used only in type positions
  (annotations, generics, `implements`, `typeof X` inside a type) or not used
  at all is not used as a value. `new X`, a call, `extends`, a decorator, JSX
  and `export { X }` are. An import that names nothing (`import "./setup"`)
  runs the module and is never type-only. A file that imports itself makes no
  edge.
- **Connected files** (`n`) are the files with at least one edge. Files with
  none are **orphans**: standalone scripts, framework entry points. The
  report counts them, and they neither raise nor lower the score, unless
  package edges alone put one on a cycle.
- **Cycles** are found on value edges only, in Python with the package edges
  (see [Languages](#languages)). The compiler erases a
  type-only import, so it cannot make a cycle at run time. The report
  counts the files in such cycles as `files_in_cycles`, and `cycles`,
  `cycle_groups` and the cycle offenders use value edges too. A cycle that
  exists only through unmarked type edges does not exist at run time, but it
  becomes a real cycle the day someone uses the name as a value.
  Maintainers of large projects (Grafana, GCHQ Bailo) spend months removing
  such cycles by writing `import type`. So acyclicity is the mean of two
  scores of the form `1 − sqrt(files in cycles / connected files)`. The
  first counts value edges only. The second counts value, lazy and unmarked
  type edges, and its file count is `files_in_potential_cycles`. An
  unmarked or lazy cycle costs half, and a marked one costs nothing. `compare`
  does not count a new lazy cycle as a new cycle. It can still fail on the
  score, which such a cycle lowers. The count
  `unmarked_type_only_edges` gives the unmarked edges, and `type_only_edges`
  counts both kinds of type edge. A **cycle group**
  is a set of two or more files that all reach each other (a strongly
  connected component). The number of **cycles** that the report shows and
  `compare` guards is the number of *independent* cycles. For each group
  that is its runtime edges minus its files plus one, and at most that many
  imports have to go before the graph is acyclic. One can be enough: a single
  import in aiohttp closes all 52 of its cycles. The number of groups
  behaves differently. The number of cycles goes up with every import added
  inside a tangle, so a clean-up that replaces one import with several can
  raise it.
- **Modularity**: a **module** is a directory. It is taken either together
  with everything below it or with only the files directly in it, and in the
  second case its subdirectories are cut into modules of their own. So a
  feature folder split into `components/` and `hooks/` can count as one
  module and not three. Let `m` be the number of edges. For each module `c`
  let `e_c` be the edges between its files, `out_c` the edges leaving its
  files and `in_c` the edges entering its files. Edges inside the module
  count in both. Then `Q = Σ_c (e_c/m − (out_c/m)·(in_c/m))`. Of all cuts of
  the directory tree the one with the highest `Q` counts, and the report
  gives it as `modularity_q`. The metric is that `Q` divided by
  `1 − Σ_d (out_d/m)·(in_d/m)`, taken over the single directories `d`. The
  divisor is the best any cut could reach, so the metric lies between 0 and
  1. Joining folders is not free. The chance term `out·in` of a joined
  module grows faster than its parts', so one module around the whole code
  base has `Q = 0`, and two tangled folders joined into one still score low.
  A directory is the folder a file sits in directly. The metric is not
  measured when fewer than two directories have edges.
- **Propagation cost** is the share of the other connected files that an
  average connected file depends on, directly or through other files. It is
  the mean number of transitive dependencies, divided by `n − 1`. This is
  Lakos' cumulative component dependency (CCD) put on a 0–1 scale, and the
  report also gives CCD, ACD and NCCD. The square root spreads out the range
  that real code bases occupy, roughly 1 % to 30 %. Coupling and depth use
  all edges of all four kinds. They are not measured with fewer than
  two connected files.
- **Fan-out** is the number of scanned files a file imports. A file over the
  budget of 15 is listed as a **god file**. Only the imports over the budget
  count against the score.
- **Longest chain** is counted in steps. A file is one step, and so is a
  whole cycle group. Depth has no weight in the score. It is reported for
  information. In four of ten documented cycle clean-ups, untangling a cycle
  group made the longest chain longer, and depth punished the clean-up: xterm.js
  removed its last cycles and lost 203 points. `compare` fails on more
  cycles and on more files in cycles, whatever the score does. A chain of
  `2·log2(n + 1)` steps is free. That is twice the height of a balanced tree
  of the same size. `log2` is interpolated linearly between powers of two
  (`log2(6) = 2.5`).
- **Main sequence** (Robert C. Martin), with a directory as the package.
  Instability is `I = Ce / (Ca + Ce)`. `Ce` is the number of the directory's
  files that import a file outside it, and `Ca` is the number of outside
  files that import into it. Abstractness `A` is the share of the
  directory's exported declarations that are interfaces, type aliases or
  abstract classes, and it is 0 when the directory exports nothing. Distance
  is `D = |A + I − 1|`. The mean is weighted by the directories' file
  counts. Directories with no edge in or out are left out, and the metric is
  not measured when fewer than two directories remain. Python has few
  abstract classes, so there the metric is reported and does not count: its
  weight is 9 % times the share of scanned files that are not Python. In a
  mixed tree the mean still includes the Python directories.
- A **boundary violation** is an edge that breaks a rule of `ascore.toml`.
  Type-only edges are included. A file belongs to the first `packages`
  pattern that matches it, and to the first layer one of whose `paths`
  matches it. It may belong to none. An edge is a violation when the
  imported file is in a package and the importer is not in that same
  package. An importer in no package counts as outside. The rule text is
  `crosses a package boundary`. Otherwise an edge is a violation when both
  files are in a layer and the imported file's layer comes later in the list
  than the importer's. The rule text is
  `<importer layer> imports <imported layer>`. One edge is at most one
  violation. The metric is not measured without `packages` and `layers`, or
  when the graph has no edges.
- **Dead code** starts from the **entries**, the scanned files that match
  `entries` in `ascore.toml`. Without `entries` the metric is not measured,
  its weight goes to the other metrics, its counts stay 0, and the test
  files are not read. A file is **unreachable** when no entry reaches it
  along the edges. In Python the `__init__.py` files around a reachable file
  are reachable too. An entry is reachable. An exported name is **unused**
  when it is in a file that is not an entry, no import uses that name, and
  no import uses the file as a whole. The names are these: `default` for a
  default export, `b` for `export { a as b }`, and none for
  `export * from`. An import uses the names it lists: `import { a as b }`
  uses `a`, and a default import uses `default`. It uses the whole file when
  it is a namespace import (`import * as`), an import without names
  (`import "./x"`), `export * from`, `import()` or `require()`. The test
  files that the default exclusions skip are read for what they import and
  for nothing else. The names they use count as used, but they are never
  files of the graph and they change no other number. The metric is not
  measured when the denominator is 0.

`--json` prints each sub-metric and the counts (files, edges, cycles, god
files, longest chain, CCD/ACD/NCCD, raw Q, …). It also prints the ten worst
offenders of each kind. Those are the largest cycle groups with their files,
the files with the highest fan-out, fan-in and number of transitive
dependencies, the longest chain, and the directories farthest from the main
sequence. The boundary violations (importer, imported file, rule), the
unused exports and the unreachable files are listed too, sorted, up to 50 of
each.

### Why the number is stable

Every sub-metric is a ratio over the whole graph, so one file or one import
changes it by about one part in the size of the code base. Nothing hangs on
a single maximum except the longest chain, and the longest chain carries a
small weight.

The tests of this repository hold that on a generated code base of 300
files. A new file, a new import, a deleted file or a new unused export moves
the score by at most 10 points. A whole new folder of files, one percent of that code base at
once, moves it by more, but well inside the default margin. A file that
starts importing 80 others, or a cycle closed across the layers, moves it by
hundreds or thousands.

### Why it is the same everywhere

- Files are processed in parallel but indexed in path order, and every list
  is sorted before it is used or printed.
- Only the `.gitignore` files inside the scanned directory apply. The user's
  global gitignore and `.git/info/exclude` do not, because they differ from
  machine to machine. The `.gitignore` files apply even without a `.git`
  directory, so a `git archive` tree and a checkout score the same.
- Imports are never resolved through `node_modules`, so installing
  dependencies does not change the number. Workspace packages are found by
  the `name` in the `package.json` files of the tree itself.
- The arithmetic uses only operations that IEEE 754 defines exactly. That
  includes a `log2` built from integer operations. So x86-64 and arm64 agree
  to the last digit.

Scores can be compared only between runs of the same `score_version`, which
`--json` shows. `compare` refuses reports of different versions.

Score version 2 differs from version 1 in two sub-metrics. The longest chain
counts a cycle group as one step and no longer counts all its files.
Modularity takes the best cut of the directory tree, where it used to take
one module per directory. Both changes can only raise a score. A baseline
report saved with version 1 has to be written again.

Score version 3 adds the `boundaries` and `dead_code` sub-metrics and moves
the weights to 20, 16, 16, 12, 8, 8, 10 and 10 %, in the order of the table.
It changes the score of every tree. A report written by an older version
still loads, but `compare` refuses it because the versions differ. Write the
baseline again.

## Trends in the wild

These charts are here for fun. Each one shows how the number of one
well-known open-source repository moved over its history. They were drawn by
[`tools/history`](tools/history/README.md), which checks out one commit a
month (or a week) from the default branch and scores each with the same
ascore binary.

A chart is quick to make. The first one below has 43 points, one a month
over four years, and on a laptop it takes about 4 seconds to check out,
score and draw once the repository is cloned. Tracing its steps to their
commits takes 17 seconds more.

Read the shape and not the height. The vertical axis is the change since
the first measured commit, and no chart prints a score. Each repository has
its own chart and its own zero. The charts do not rank the repositories and
they cannot be compared with one another. The lower panel shows which
sub-metric moved. The numbered steps name the commit that caused most of
each one.

Two things bend the pictures. The first measured commit is often a handful
of files, and a tree that small scores high because it has little to get
wrong. Two of the repositories are SDKs written by a code generator, and
their shape is the generator's shape.

### Does the number see a clean-up?

We looked for repositories where the maintainers say in public that they
cleaned up the structure, and asked whether the chart shows it. Ten were
found. The expected direction of each was written down before anything was
measured. Eight went up, one stayed flat as expected, and one could not be
measured before its clean-up. The orange line or band marks the clean-up.

![Architecture trend of cornerstonejs/cornerstone3D](docs/trends/clean-ups/cornerstone3D.svg)

cornerstone3D removed all its circular dependencies in
[one pull request](https://github.com/cornerstonejs/cornerstone3D/pull/1433).
The files in cycles went from 356 to none. The step stands two months to
the right of the line, because the commit was made on the branch of the
next major version and reached the default branch in October 2024.

![Architecture trend of MetaMask/metamask-extension](docs/trends/clean-ups/metamask-extension.svg)

MetaMask removed its cycles over sixteen months, under
[one tracking issue](https://github.com/MetaMask/metamask-extension/issues/29736).
The repository grew by more than half in that time and the line still went up.

![Architecture trend of grafana/grafana](docs/trends/clean-ups/grafana.svg)

Grafana [is still at it](https://github.com/grafana/grafana/issues/117123).
Much of the work is writing `import type` where a name is used only as a
type. Such a cycle does not exist at run time, and ascore charges half for
it until the import is marked.

In four of the ten the clean-up is the largest thing on the chart or close
to it. In the others it is there, but the same two years hold bigger moves
that nobody announced. The number sees a clean-up. It does not tell one
from other events unless someone labels it.
[All ten charts](docs/trends/clean-ups.md) are on one page, the flat ones
too. These ten are TypeScript. [Five Python charts](docs/trends/python-clean-ups.md)
say the same, less clearly: each of the three clean-ups that removed cycles
raised the score, one of them by 4 points, and splitting one large module
lost 91.

These ten cases and 81 merged pull requests are also what the formula of
`score_version` 4 was checked on. Depth lost its weight there: it punished
the removal of cycles.

### anthropics/anthropic-sdk-typescript

![Architecture trend of anthropics/anthropic-sdk-typescript](docs/trends/anthropic-sdk-typescript.svg)

The SDK is generated by Stainless. It starts as 3 files and ends as 600.
The number fell in the summer of 2023, when the repository switched to the
generated SDK and then moved its code into `src`. It came back in October
2023 with a commit named "eliminate circular imports". Nobody told the
tool about that commit. Since then the line has gone down in steps, and
the sub-metric behind it is acyclicity. At the end 18 files are in a cycle
at run time. Another 222 are in cycles that exist only through imports
used as types and not written `import type`.

### openai/openai-node

![Architecture trend of openai/openai-node](docs/trends/openai-node.svg)

This one is generated by Stainless too, from version 4 on. The chart starts
at 5 files. The one large step is the merge of version 4 in August 2023,
which replaced the whole library. Two steps up follow in the next two
months. The one cycle that is real at run time is 18 files of a vendored
library, `zod-to-json-schema`, which is recursive by design. With unmarked
type imports counted, 86 files are in cycles.

### openai/openai-agents-js

![Architecture trend of openai/openai-agents-js](docs/trends/openai-agents-js.svg)

Written by hand, with one point a week. The repository grew from 255 files
to 805 in a year and a half and the number stayed inside a narrow band. One
commit in January 2026 stands out as a step down.

### vuejs/core

![Architecture trend of vuejs/core](docs/trends/core.svg)

Eight years of history. The rise in May 2019 is the commit named "wip:
switch to new implementation". After 2019 the line is flat for long
stretches and moves in a few steps. ascore does not read `.vue` files, but
this repository holds the framework and not an application, so little is
left out.

The charts were measured on 2026-12-15 by ascore 0.4.0, `score_version` 4.
They are redrawn by hand when `score_version` changes.

## Languages

ascore reads TypeScript and JavaScript (`ts tsx mts cts js jsx mjs cjs`)
and Python (`py pyi`).

Reading Python raised `score_version` to 5. A
tree without Python files scores as it did under version 4. A tree that
holds Python files beside its TypeScript now counts them, so its number is
not comparable with an older one.

Python is read as follows. Every `import` and `from ... import ...`
statement counts, also inside `try` blocks. An import inside a function is a
lazy edge. An `__init__.py` without code is not a file of the graph, and an
import of it makes no edge. A stub `b.pyi` beside its module `b.py` is
not a file of the graph either. A stub with no module beside it is a file like any other.
An import of `a.b.c` also runs `a/__init__.py` and `a/b/__init__.py`. Such a
*package edge* counts when ascore looks for cycles and for unreachable files,
and nowhere else: nobody wrote it, so it is not in `edges`, fan-out, coupling
or modularity. There is none when the importing file lies inside that package,
because the package is running already. Stubs have none, because they do not
run. An import of a compiled, excluded or missing module still has them, when
the package belongs to the same project as the importing file. When a
module calls `lazy_loader.attach_stub`, the imports of its stub are its own lazy
imports. An import under
`if TYPE_CHECKING:` is the compile-time-only import. Modules are looked up
under source roots: the scanned directory, its `src`, and the directories
that each `pyproject.toml` names (`tool.setuptools.packages.find.where` and
`tool.poetry.packages`). When none of them has the module, a package that
imports one of its own submodules by the full name (`import spack.config`
inside `lib/spack/spack`) is also looked up from the directory above it, for
its own files only. A package called like a standard library module is not,
unless it is made of stubs. An import may lead through a symbolic link to a directory
of the tree. A class is abstract when it derives from `ABC` or
`Protocol` or has `metaclass=ABCMeta`. A name with a leading underscore
is private and not an export, unless `__all__` lists it. `from . import x`
is an edge to the module `x`, or to the package's `__init__.py` when that
file binds `x`; otherwise it counts as unresolved. Dynamic imports
(`importlib.import_module`, `__import__`) are not edges. Changes to
`sys.path` at run time are not followed. Cython sources (`pyx`, `pxd`) are
not read, and an import of one counts as unresolved. A file that
is not UTF-8 is read in the encoding its first two lines declare; without a
known one, its foreign characters are replaced. A file
whose expressions nest about two hundred thousand deep stops the scan. Nothing is read from
an installed environment. A virtual environment in a directory with another name than
`venv` or a hidden one must be in `.gitignore` or in `exclude`.

The Python rules were checked on 59 merged pull requests whose titles say
they remove an import cycle and on 25 that change only documentation or
tests. The score of the second set never moved.

Nothing else in ascore knows a programming language. The graph, the eight
sub-metrics, the report and `compare` work on files, directories and
imports, and every language with modules has those. A language is one module
behind one interface, in `src/lang/`. It names its file extensions and its
default exclusions. It reads the imports and exported declarations of one
file, and it resolves an import to a file of the tree. TypeScript's `import
type` is the general notion of an import that exists only at compile time.
A directory is the package in Go, Java and Python as well.

So adding a language is a new file in `src/lang/` and one line in the list
of languages. A mixed repository then gets one graph and one number. The
scores of existing code bases do not change when a language is added.

## Why this tooling

The speed target decides the stack: a pull-request check that nobody waits
for. This is what was considered, as checked in December 2026:

| Tool | Role | Why chosen or not |
| --- | --- | --- |
| [`oxc_parser`](https://oxc.rs) | parse JS/TS/JSX | Chosen. It is the fastest *established* JS/TS parser available as a Rust library. In the [benchmark its authors maintain](https://github.com/oxc-project/bench-javascript-parser-written-in-rust), SWC takes about 2.7 times as long. It hands back the module record (imports, re-exports, dynamic imports, `import type`) directly, so no syntax tree has to be walked for ES modules. |
| [`oxc_resolver`](https://github.com/oxc-project/oxc-resolver) | specifier → file | Chosen. It is a Rust port of webpack's `enhanced-resolve` with the TypeScript parts built in: `tsconfig.json` `paths`, `extends` and project references, `package.json` `exports` / `imports`, index files, `.js` → `.ts` extension swaps. oxlint and Rolldown use it. |
| [`ruff_python_parser`](https://github.com/astral-sh/ruff) | parse Python | Chosen. It parsed the 1,784 files of the Python 3.12 standard library in 162 ms on one thread. tree-sitter-python took 2,000 ms and rustpython-parser 583 ms, and rustpython-parser also rejected valid Python 3.12 f-strings. The cost is a git dependency, because ruff's crates are not on crates.io, and 1.3 MB of binary. |
| [`ignore`](https://crates.io/crates/ignore) | walk the tree | Chosen. It is ripgrep's parallel directory walker, and it implements `.gitignore` semantics exactly. |
| [`rayon`](https://crates.io/crates/rayon) | parallelism | Chosen. Parsing and resolving are independent per file, and an order-preserving parallel map keeps the result deterministic. |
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

## Credits

The metrics are borrowed ideas. None of the code is borrowed.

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
  the idea. It shares no formulas and no code, so the two numbers cannot be
  compared.

## Limits

- ascore reads only JavaScript, TypeScript and Python for now (see
  [Languages](#languages)). It does not read Vue, Svelte and Astro
  single-file components.
- A value may be imported and used only as a type. In a TypeScript file
  ascore sees this from the scopes of the file alone, with no type analysis,
  and takes the import as an unmarked type edge. It does not see a type that is
  re-exported (`export { X } from`) and then used as a type. It never does
  this in a JavaScript file. It stops when the `tsconfig.json` of the file
  keeps such imports (`verbatimModuleSyntax`, `preserveValueImports`, or
  `importsNotUsedAsValues` set to `preserve` or `error`), or sets
  `emitDecoratorMetadata`, which makes the compiler emit the parameter types
  of a decorated class. Then only a written `import type` counts. The name a
  classic JSX transform calls (`React`, `h`) is not seen as used when it is
  imported from a file of the tree.
- Imports with a computed specifier (`require(name)`) are not edges.
- A `tsconfig.json` that `extends` a configuration from an npm package
  cannot be followed without `node_modules`. `paths` that point into
  `node_modules` resolve to nothing scanned.
- Function-level measures (complexity, duplication) are out of scope, and
  so is dead code inside a file. ascore measures structure between files.
  Dead code is read between files only, from the names that imports use. A
  name looks unused when it is used only through a computed access
  (`ns[name]`) or from a language ascore does not read. Dead code is
  measured only when `entries` lists the real entries of the code base.
  Without it, no file is judged unreachable or unused.
- The main-sequence metric was designed for object-oriented packages. A
  folder of plain utility functions is "stable and concrete", and it scores
  badly on the metric even when it is harmless. That is why the weight of
  the metric is small.
- Above 40,000 dependency groups the transitive-dependency count is taken
  from an evenly spaced sample of 2,000 files and not from all of them. It
  is still deterministic.

## Releases

A release is cut by a pull request that changes `version` in `Cargo.toml`.
When it is merged into `main`, the release workflow builds the binaries,
creates the tag and publishes them, and it pushes the Docker image
`ghcr.io/drew2a/ascore`. A merge that leaves the version alone releases
nothing.

The tag sits on a commit that the workflow adds on top of the merged one. It
changes one file, `action.lock`, which names the release and the SHA-256 of
its binaries for the GitHub Action. That commit is not on `main`. There
`action.lock` keeps naming an earlier release, and this repository's own
check runs that one, until a pull request copies the new sums in.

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
