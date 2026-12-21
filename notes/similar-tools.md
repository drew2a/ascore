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

## Adding a tool

Give the link, the stars and the last push with the date, the languages, and
the number if there is one. Say so if you ran it.
