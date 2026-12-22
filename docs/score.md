# What the number means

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
plain `ascore` prints `not measured` and says why on standard error. It also
names up to three folders, when they hold most of the files without
imports. When
such a folder is not source, as with test data or the migrations of a Django
project, `--exclude` leaves it out. The sub-metrics and counts are still
reported. A tree with no imports between its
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

## Definitions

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
  (see [Packages](languages.md#packages)). The compiler erases a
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
  score, which such a cycle lowers, so it names the files that are new in
  one. The count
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

## The report

`--json` prints each sub-metric and the counts (files, edges, cycles, god
files, longest chain, CCD/ACD/NCCD, raw Q, …). It also prints the ten worst
offenders of each kind. Those are the largest cycle groups with their files,
the files with the highest fan-out, fan-in and number of transitive
dependencies, the longest chain, and the directories farthest from the main
sequence. The boundary violations (importer, imported file, rule), the
unused exports and the unreachable files are listed too, sorted, up to 50 of
each.

## Why the number is stable

Every sub-metric is a ratio over the whole graph, so one file or one import
changes it by about one part in the size of the code base. No part of
the score hangs on a single maximum. The longest chain would, and it has no
weight.

The tests of this repository hold that on a generated code base of 300
files. A new file, a new import, a deleted file or a new unused export moves
the score by at most 10 points. A whole new folder of files, one percent of that code base at
once, moves it by more, but well inside the default margin. A file that
starts importing 80 others, or a cycle closed across the layers, moves it by
hundreds or thousands.

## Why it is the same everywhere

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

## Score versions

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

Score version 6 scans Python files in directories that are build output or
tests only in JavaScript: `build`, `dist`, `out`, `coverage`, `cypress` and
`playwright`. The formula is the same, and a tree without such Python files
keeps its number.

A mixed repository gets one graph and one number. When ascore learns a
language, a tree without files of that language keeps its score. A tree that
holds such files now counts them, so its number is not comparable with an
older one. Python came with `score_version` 5, Rust with 7, Go with 9, and
Vue, Svelte and Astro components with 10.

Score version 8 finds a Python package that imports itself by its own name
when an `__init__.py` with no code lies above it and nothing imports that
outer package by name, as in `python/__init__.py` over `python/paddle`. Before,
such a package was read as an outside library. A tree without that layout
keeps its number.

## Limits

- ascore reads only JavaScript, TypeScript, Python, Rust and Go for now (see
  [How ascore reads each language](languages.md)). Of a Vue, Svelte or Astro
  component it reads the scripts and not the template.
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
- In a tree of several languages a Go package is one node and weighs as much
  as one file of another language. A tree with many more files of another
  language than Go packages is scored mostly by that language. When fewer
  than half of all nodes take part in an import, the tree gets no score,
  which a large front end beside a Go back end can cause.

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
