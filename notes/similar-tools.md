# Tools like ascore

Who else looks at the structure of a code base, and how close they stand.
Stars and dates are from GitHub on 17 December 2026. What a tool does is taken
from its README. None of them was run for this list. Fifteen were run later
to be timed, and the times are in `docs/tooling.md`, under "Beside similar
tools".

Two things make a tool close to ascore: it gives the architecture one number,
and it compares a change with the code before it.

## One number, mostly about the import graph

| Tool | Stars, last push | Languages | The number | Comparing |
| --- | --- | --- | --- | --- |
| [archy](https://github.com/hslee16/archy) | 12, December 2026 | Python | 0 to 1, the geometric mean of modularity, acyclicity, depth, equality and complexity | `archy score --compare-to <ref>`, with Markdown for a pull request; `--strict` fails on a drop |
| [sentrux](https://github.com/sentrux/sentrux) | 3,353, March 2026 | 52, through tree-sitter plugins | 0 to 10,000, from modularity, acyclicity, depth, equality and redundancy | `sentrux gate` against a saved baseline |
| [unknot](https://github.com/PatternVoid/unknot) | 7, December 2026 | TypeScript, JavaScript | a grade from A to F and a knot index: findings with weights | fails on findings that its saved baseline does not have |
| [architect](https://github.com/camilooscargbaptista/architect) | 56, December 2026 | 7 | 0 to 100, from four dimensions whose weights depend on the stack | keeps a history of scores and reports a drop; `min_overall_score` sets a floor |

archy is the closest. Like ascore it measures modularity, cycles and propagation
cost (only a diagnostic there, the coupling metric here), and it compares with a
git reference. It reads Python alone. sentrux is where the scale of 0 to 10,000 comes from, see the credits in
`docs/score.md`.

## One number, about more than architecture

| Tool | Stars, last push | Languages | What goes into the number |
| --- | --- | --- | --- |
| [fallow](https://github.com/fallow-rs/fallow) | 5,535, December 2026 | TypeScript, JavaScript | a health score of 0 to 100; next to it dead code, duplication, complexity, cycles, boundaries. `fallow audit` blocks only what a pull request adds |
| [desloppify](https://github.com/peteromallet/desloppify) | 4,290, October 2026 | 29 | mechanical findings and the opinion of a language model |
| [pyscn](https://github.com/ludo-technologies/pyscn) | 1,127, December 2026 | Python | 0 to 100 and a grade from A to F, for the whole code base |
| [trellis](https://github.com/jayminwest/trellis) | 46, November 2026 | TypeScript | large functions, duplication and cycles; fails on a regression against a saved report |

## Findings about structure, without one number

| Tool | Stars, last push | Languages | What it finds |
| --- | --- | --- | --- |
| [deslop-please](https://github.com/deterministic-machines/deslop-please) | 1,929, December 2026 | Rust, TypeScript, JavaScript, Go, Python, Swift, Java, Kotlin, C++ | module cycles, tangles, leaked fields, shallow modules. 15 of the 92 pull requests in the Rust calibration name it |
| [codeint](https://github.com/avidianity/codeint) | 19, December 2026 | TypeScript, JavaScript, Rust, Python, Go, C#, PHP and others | duplication, erosion, verbosity and import cycles, each as its own number; `codeint diff main` |
| [smackdebt](https://github.com/bosun-ai/smackdebt) | 7, December 2026 | 12, among them TypeScript, Python, Rust, Go, Java | technical debt for coding agents, dependency cycles among it |
| [archkeel](https://github.com/rapiddweller/archkeel) | 17, December 2026 | Rust, TypeScript, Python, Dart | boundaries and declared changes, cycles |

## Rules that you write yourself

| Tool | Stars, last push | Languages |
| --- | --- | --- |
| [dependency-cruiser](https://github.com/sverweij/dependency-cruiser) | 7,540, December 2026 | JavaScript, TypeScript |
| [ArchUnit](https://github.com/TNG/ArchUnit) | 3,937, December 2026 | Java |
| [tach](https://github.com/tach-org/tach) | 2,895, October 2026 | Python |
| [import-linter](https://github.com/import-linter/import-linter) | 1,299, December 2026 | Python |
| [go-arch-lint](https://github.com/fe3dback/go-arch-lint) | 636, December 2026 | Go |
| [steiger](https://github.com/feature-sliced/steiger) | 473, December 2026 | file structure of any project |

## Graphs and dead code

| Tool | Stars, last push | Languages | What it does |
| --- | --- | --- | --- |
| [knip](https://github.com/webpro-nl/knip) | 12,864, December 2026 | JavaScript, TypeScript | unused files, exports and dependencies |
| [madge](https://github.com/pahen/madge) | 10,193, January 2026 | JavaScript, TypeScript | the graph of modules and its cycles |
| [cargo-modules](https://github.com/regexident/cargo-modules) | 1,298, December 2026 | Rust | the modules of a crate and their graph |
| [skott](https://github.com/antoine-coulon/skott) | 882, September 2026 | JavaScript, TypeScript | the graph of modules and its cycles |

## Commercial

Named in archy's survey and not looked at here:
[CodeScene](https://codescene.com/product/code-health) (a Code Health score
that also uses the git history), Structure101 (now part of Sonar), Sonargraph,
NDepend and Lattix.

## How the closest ones check their score

ascore is checked on merged pull requests: those whose authors say they removed
a cycle must raise the score, and those on documentation must leave it alone.
The data are in `notes/calibration/`.

archy checks other things, in its `docs/SCORING.md`: that its axes do not
repeat each other on 29 projects, and that the score moves the right way after
artificial changes with a known sign. It lists its own weak points openly. The
README of sentrux and of unknot describe no such check; their other documents
were not read. trellis calls its scoring formula provisional.

archy's `docs/LEARNINGS.md` has a survey of the field from May 2026, wider than
this one for Python.

## What each can do

As of 22 December 2026. Fifteen tools, ascore among them, were run on small
repositories on 21 December. The row of desloppify is from its README, and so
is a cell that says "README". The evidence for every cell is in
[`calibration/similar-tools/features.md`](calibration/similar-tools/features.md).

TS, Py and Rs are TypeScript, Python and Rust. "Languages" names those of the
four tried, with Go, that the tool read; many read more. "Sees a cycle" names
the languages where it found the import cycle put there for the test. Go has
none, because its compiler refuses them. "Fails a pull request" means that the
command exits with an error when a commit adds a cycle, and with 0 when a
commit removes it.

| Tool | Languages | Sees a cycle | One number | Compares with earlier code | Fails a pull request |
| --- | --- | --- | --- | --- | --- |
| ascore 0.10.0 | TS, Py, Rs, Go | TS, Py, Rs | 0 to 10,000 | two folders; no git reference, no saved baseline | `compare` |
| sentrux 0.5.7 | TS, Py, Rs, Go | TS, Py; Rs in one form of three | 0 to 10,000 | a saved baseline | `gate` |
| architect 10.0.0 | TS, Py, Rs, Go | TS | 0 to 100 and a letter | only on GitHub, with a token (README) | `check` with a rules file, TS only |
| archy 0.67.1 | Py | Py | 0 to 1 | a git reference or a snapshot | `diff --strict` |
| pyscn 1.34.0 | Py | Py | 0 to 100 and a grade | no | `check --select deps`; plain `check` lets a cycle pass |
| fallow 3.59.1 | TS | TS | 0 to 100 and a letter | a git reference or a saved baseline | `audit` |
| trellis, commit 9647202 | TS | TS | 0 to 100, lower is better | a saved report | with a policy file |
| unknot 0.2.1 | TS | TS | a knot index, lower is better, and A to F; from 50 files up | a file of known findings | plain run |
| madge 8.0.0 | TS | TS | no | no | `--circular` |
| dependency-cruiser 18.9.1 | TS | TS, with a rule | no | a file of known violations | with a rule of severity `error` |
| deslop-please 0.3.0 | TS, Py, Rs, Go | Py, Rs; TS in one form of two | no | a file of known findings | plain run; it passed the TS cycle that it missed |
| codeint 0.14.0 | TS, Py, Rs, Go | TS, Py, Rs | no, a ratio for each metric | a git reference | `diff` |
| smackdebt 0.4.1 | TS, Py, Rs, Go | TS, Py, Rs | no | a saved baseline; its `diff` with a git reference missed the cycle | `gate` |
| knip 6.57.0 | TS | TS | no | no | with the rule `cycles` set to `error` |
| skott 0.35.12 | TS | TS | no | no | plain run |
| desloppify (README) | 29, TS, Py, Rs and Go among them | not run | a score, partly from a language model | keeps its state in a folder | no gate of its own |

## On pull requests with a known effect

ascore is checked on pull requests whose effect is known from what their
authors said. On 22 December 2026 twelve other tools were run on the same
kind of material. Each tool ran on the tree before and on the tree after, with
its default settings and at most 600 seconds for a run. There are three kinds
of material:

- **Set A**: merged pull requests whose title says that an import cycle is
  removed. The number should get better.
- **Set C**: merged pull requests whose title speaks of documentation. The
  number should stay.
- **Reference cases**: ten large clean-ups in TypeScript, with the effect
  written down before ascore was measured on them.

A number has moved when it changed by more than a quarter of one percent of
its scale: 25 points for ascore. A count of cycles has moved when it changed
at all, and so has unknot's index, which has no upper end. "Not read" means
that the tool gave no number for one of the two trees. The rules were written
before the measurement, in
[`calibration/similar-tools/protocol.md`](calibration/similar-tools/protocol.md).

Read the tables with this in mind:

- The sets are about import cycles. A tool that also weighs complexity,
  duplication or dead code may be right about what it measures and still not
  move here.
- A title names the obvious cases. Some pull requests of set A do not remove
  a cycle that a reader of static imports can see.
- The trees are as cloned, with no dependencies installed. A tool that
  resolves imports through installed packages sees less than it would on a
  developer's machine.

### The new set

These pull requests were collected for this comparison, from repositories
that ascore's calibration had not used. Those with fewer than 20 source files
are left out. A row that says "cycles" is a tool without one number for the
architecture, judged by its count of cycles.

Set A, TypeScript:

| Tool | Pull requests | Better | Same | Worse | Not read |
| --- | ---: | ---: | ---: | ---: | ---: |
| ascore | 43 | 27 | 15 | 0 | 1 |
| sentrux | 43 | 24 | 17 | 2 | 0 |
| architect | 43 | 8 | 35 | 0 | 0 |
| fallow | 43 | 18 | 23 | 1 | 1 |
| trellis | 43 | 9 | 32 | 2 | 0 |
| unknot | 43 | 19 | 16 | 4 | 4 |
| unknot, grade | 43 | 5 | 33 | 1 | 4 |
| madge, cycles | 43 | 25 | 17 | 0 | 1 |
| dependency-cruiser, cycles | 43 | 20 | 23 | 0 | 0 |
| deslop-please, cycles | 43 | 10 | 26 | 0 | 7 |
| codeint, cycles | 43 | 21 | 18 | 4 | 0 |
| smackdebt, cycles | 43 | 22 | 18 | 3 | 0 |

Set A, Python:

| Tool | Pull requests | Better | Same | Worse | Not read |
| --- | ---: | ---: | ---: | ---: | ---: |
| ascore | 41 | 18 | 17 | 2 | 4 |
| sentrux | 41 | 9 | 29 | 3 | 0 |
| architect | 41 | 0 | 41 | 0 | 0 |
| archy | 41 | 3 | 24 | 11 | 3 |
| pyscn | 41 | 4 | 32 | 3 | 2 |
| deslop-please, cycles | 41 | 10 | 29 | 0 | 2 |
| codeint, cycles | 41 | 11 | 29 | 1 | 0 |
| smackdebt, cycles | 41 | 10 | 28 | 3 | 0 |

Set A, Rust:

| Tool | Pull requests | Better | Same | Worse | Not read |
| --- | ---: | ---: | ---: | ---: | ---: |
| ascore | 44 | 23 | 20 | 0 | 1 |
| sentrux | 44 | 11 | 28 | 5 | 0 |
| architect | 44 | 2 | 37 | 4 | 1 |
| deslop-please, cycles | 44 | 22 | 16 | 3 | 3 |
| codeint, cycles | 44 | 12 | 26 | 6 | 0 |
| smackdebt, cycles | 44 | 18 | 18 | 8 | 0 |

Set C: every tool held its number, to the last digit, on every documentation
pull request that it read. There were 22 in TypeScript, 20 in Python and 19 in
Rust.

ascore has the most "better" in each language. In Rust the lead is one pull
request, and it is gone when only the pull requests that were read are
counted: 23 of 43 for ascore, 22 of 41 for deslop-please.

Where other tools did better than ascore:

- **Trees without a score.** ascore gives none when fewer than half of the
  scanned files import another scanned file or are imported by one. That
  happened on 12 of the 189 pull requests of sets A and C, python/cpython and
  rust-lang/rust-analyzer among them. sentrux, codeint and smackdebt gave a
  number on all 189.
- **Cycles in Python.** ascore's score got better on 18 pull requests, but its
  count of cycles fell on only 6 of the 41. The count fell on 11 for codeint,
  on 10 each for archy, deslop-please and smackdebt, and on 7 for sentrux.
  This turned out to be a fault of the comparison and not of ascore. The count
  that was recorded leaves out cycles through an import inside a function,
  which ascore reports apart as potential cycles. On 10 of the 13 pull
  requests where the score rose and the count stood still, it was such a cycle
  that was removed (issue 95).
- **Wrong direction in Python.** ascore got worse on 2 pull requests.
  deslop-please and architect got worse on none, though architect did not
  move at all. Both pull requests were read afterwards, and both add a cycle
  as ascore counts them: one under a title that speaks of fixing cycles, one
  with a new import inside a function (issue 95).
- **Removed cycles that ascore's score did not show.** In Rust deslop-please
  got better on 7 pull requests where ascore stayed the same. In TypeScript
  madge, sentrux, unknot and smackdebt each did so on 4.

### The reference cases

The first case, microsoft/TypeScript, is expected to get worse for a reader of
imports: it moved from namespaces, which need no imports, to modules. The
other nine are expected to get better. n8n was called a weak case from the
start. The expectations are in
[`calibration/known-cleanups/cases.md`](calibration/known-cleanups/cases.md).
ascore's formula was changed after it was measured on these cases, so they are
new only to the other tools.

| Case | ascore | sentrux | architect | fallow | trellis | unknot | madge | dependency-cruiser | deslop-please | codeint | smackdebt |
|---|---|---|---|---|---|---|---|---|---|---|---|
| microsoft/TypeScript | not read | worse | same | worse | not read | not read | worse | not read | worse | worse | worse |
| cornerstonejs/cornerstone3D | better | worse | same | better | same | better | better | better | same | better | same |
| KittyCAD/modeling-app | same | same | same | same | same | worse | same | same | same | same | same |
| MetaMask/metamask-extension | better | worse | worse | better | worse | worse | better | better | worse | better | same |
| grafana/grafana | better | better | worse | better | same | better | better | better | better | better | better |
| toeverything/blocksuite | better | worse | worse | better | worse | better | better | better | worse | better | worse |
| n8n-io/n8n | same | same | same | same | same | worse | same | same | same | same | same |
| excalidraw/excalidraw | better | better | worse | same | same | worse | better | better | same | worse | worse |
| xtermjs/xterm.js | better | better | better | better | same | better | better | better | same | better | better |
| microsoft/playwright | better | better | worse | better | same | worse | worse | worse | better | better | better |

ascore got better on 7 of the nine and worse on none. fallow, madge,
dependency-cruiser and codeint got better on 6. No tool got better on the two
where ascore stayed the same. On microsoft/TypeScript ascore gave no score for
the tree before, so it did not show the expected fall, though its count of
cycles rose. sentrux, fallow, madge,
deslop-please, codeint and smackdebt did.

### Do they agree?

The table counts the pull requests of set A in the new set that both tools
read. "Same way" is both better, both worse or both the same.

| Language | ascore and | Both read | Same way | Opposite ways | One moved, one stayed |
| --- | --- | ---: | ---: | ---: | ---: |
| TypeScript | sentrux | 42 | 30 | 1 | 11 |
| TypeScript | architect | 42 | 21 | 0 | 21 |
| TypeScript | fallow | 41 | 31 | 1 | 9 |
| TypeScript | trellis | 42 | 22 | 2 | 18 |
| TypeScript | unknot | 39 | 24 | 3 | 12 |
| TypeScript | madge | 41 | 32 | 0 | 9 |
| TypeScript | dependency-cruiser | 42 | 29 | 0 | 13 |
| TypeScript | deslop-please | 35 | 17 | 0 | 18 |
| TypeScript | codeint | 42 | 32 | 4 | 6 |
| TypeScript | smackdebt | 42 | 29 | 3 | 10 |
| Python | sentrux | 37 | 25 | 1 | 11 |
| Python | architect | 37 | 17 | 0 | 20 |
| Python | archy | 34 | 14 | 7 | 13 |
| Python | pyscn | 35 | 17 | 2 | 16 |
| Python | deslop-please | 36 | 21 | 0 | 15 |
| Python | codeint | 37 | 27 | 0 | 10 |
| Python | smackdebt | 37 | 22 | 1 | 14 |
| Rust | sentrux | 43 | 26 | 4 | 13 |
| Rust | architect | 42 | 20 | 3 | 19 |
| Rust | deslop-please | 40 | 27 | 3 | 10 |
| Rust | codeint | 43 | 27 | 2 | 14 |
| Rust | smackdebt | 43 | 26 | 3 | 14 |

ascore and another tool seldom move in opposite ways. archy is the exception,
with 7 of 34. Where they differ, mostly one moves and the other stays. In TypeScript ascore
goes most often with madge (32 of 41), and in Python with codeint (27 of 37).
In Rust no tool goes with it on more than 27 pull requests. Many of the
agreements are pull requests where neither tool moved. All pairs are in
[`calibration/similar-tools/results/new.md`](calibration/similar-tools/results/new.md).

### The old sets

ascore's rules were fitted to these pull requests, so its result on them
proves little, and it is kept apart. Even here it does not lead everywhere:
of 91 in Rust that remove cycles, smackdebt got better on 63, codeint on 55
and ascore on 51, and of 35 in TypeScript unknot and madge got better on 20 and
ascore on 18. In Python ascore had the most, 25 of 59, and got worse on 2. The tables are in
[`calibration/similar-tools/results/old.md`](calibration/similar-tools/results/old.md).

## Adding a tool

Give the link, the stars and the last push with the date, the languages, and
the number if there is one. Say so if you ran it.
