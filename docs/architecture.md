# Architecture overview — how ascore is built, where the structure costs us, and the steps to fix it

Written 2026-12-15, after Python was added as the second language. Point 5,
point 7 and the steps were updated on 2026-12-16, after the Python
calibration; the line counts are those of the first day. The whole
source (14 files, 2,984 lines) was read in one sitting, together with which
module imports which and how often each file changed. The facts can be
checked in the code; the reading of them and the steps are a judgement.

## The shape

ascore is one pipeline of four phases. `src/lib.rs` runs them in order, and
each hands the next a plain value.

| Phase | Module | Takes | Gives |
| --- | --- | --- | --- |
| walk | `scan` | a directory and the options | the sorted paths of sources, tests and manifests |
| parse | `scan`, through `lang` | one file's text | its imports and exported names (`SourceFile`) |
| resolve | `resolve`, through `lang` | every `SourceFile` | the graph, the import counts, the names each file has taken from it |
| score | `metrics`, `boundaries`, `dead_code` | the graph and the findings | the report |

`compare` holds two reports against each other. `main` is the command line.
`config` reads `ascore.toml`, and `patterns` matches `.gitignore`-style
patterns.

Only `lang` knows a programming language. A language is one file there
(`ecmascript.rs`, 460 lines; `python.rs`, 321 lines) that names its
extensions and exclusions, reads one file, and resolves one import. The
source is 2,984 lines in 14 files; the tests are 3,039 lines in 16 files.

The rules the whole design serves, and that every change must keep:

- **The same tree gives the same bytes.** Parallel work is collected in file
  order, nothing is read from outside the tree, and the report holds no time
  and no absolute path. A test scans one fixture at two paths and compares.
- **Speed.** Walking and parsing run on all cores; 1,783 Python files scan in
  55 ms.
- **A new language does not move an old score.** A tree with none of its
  files scores as before. The TypeScript golden fixture pins this at 5890.

## What the map shows

1. **Every metric writes into the report while it computes.** The seven
   metric functions each return a score and, on the side, fill `&mut Counts`
   and `&mut Offenders`. So the report's types, the weights and five of the
   computations sit together in `metrics.rs` (660 lines, the largest file
   and the one changed most often, in 6 of 31 commits). `boundaries.rs` and
   `dead_code.rs` compute the other two metrics; they import the report
   types from `metrics.rs`, and `metrics.rs` imports them to call them. That
   is two import cycles in a tool that fails pull requests for import
   cycles. Rust allows cycles between modules of one crate, so nothing
   breaks, but ascore would not pass its own check.

2. **ascore cannot read itself.** Its pull-request check runs on this
   repository and scans 16 files: the TypeScript demo and the Python
   calibration scripts. None of them is ascore. The cycles above were found
   by reading, not by the tool.

3. **`compare` works from lists that were cut for display.** The report
   keeps 10 cycle groups of 50 files and 50 boundary violations, and
   `compare` finds "what is new" by subtracting those lists. Past the cut it
   knows the count and not the item. Reproduced: a base with 55 layer
   violations and a head with one more, in a file that sorts last, fails
   with "boundary violations went up from 55 to 56" and names nothing. The
   author of the pull request is told to fix something and not told what.
   This is the same gap as issue 15, seen from inside.

4. **The language interface still has the shape of TypeScript.** `Import`
   carries `unused_as_value` and the name `default`, which only TypeScript
   uses. Python needed something the interface could not say: `from a import
   b` is a module or a name, and only the resolver knows which. It is carried
   by writing `a:b` into the specifier string and by a second trait method,
   `takes_whole`, that resolves the same import again. Two languages fit with
   one such patch. Go and Java resolve by what a file declares, not by its
   path, and an import there names a package of many files; the interface
   has no place for either yet.

5. **One metric means less outside TypeScript.** The main-sequence metric
   needs abstractness, the share of a directory's exports that are
   contracts. TypeScript has interfaces and type aliases everywhere. Python
   has `ABC` and `Protocol` in few files, so abstractness is near zero in
   most directories and the metric reduces to "a directory that others
   depend on is bad". The calibration confirmed it, and the metric now has no
   weight in Python: a language says through `has_abstractness` whether the
   metric means anything for it. Empty `__init__.py` files were a second
   Python effect, each an orphan. They are no longer files of the graph. The
   resolver still has to see them, or an import of an empty package lands in
   another module; so `parse_all` puts them last and `build_graph` leaves
   them out.

6. **A rule held by a comment.** The default exclusions of all languages are
   pooled and applied to every file. A Python pattern such as `env` would
   hide `src/env/` in a TypeScript project and move its score. Today only a
   comment on the trait forbids such a pattern.

7. **Small things.** `metrics.rs` asks `lang` which language owns each path,
   once for `counts.languages` and once for the weight of the main sequence.
   Scoring reaches into the reading half nowhere else. `Options::exclude_patterns` has no caller.
   `lang` imports `graph` for one enum (`EdgeKind`), and `resolve` imports
   `scan` for the `Tree` type. The comments of the neutral half (`EdgeKind`,
   `Counts`, the main sequence) speak of `import type` and interfaces.

What is fine and should be left alone: the pipeline is linear and reads top
to bottom in `lib.rs`; the graph is a plain value with no behaviour hidden in
it; the tests are as large as the source and pin a golden score, determinism
and every resolution rule; `compare` depends on the report alone.

## The steps

Each is one small pull request. The mechanical ones come first.

1. **Move the report types into `report.rs`**: done. `Report`, `Counts`,
   `Offenders`, `Findings` and their parts leave `metrics.rs`. `metrics`,
   `boundaries`, `dead_code` and `compare` import them from there. Both
   cycles go, and `metrics.rs` keeps the formula only. Mechanical; the JSON
   does not change, and the golden tests hold it. Making each metric return
   its own result, with one place that assembles the report, can follow and
   is not needed to remove the cycles.
2. **Give `compare` the full findings**: done. When both sides are directories,
   `compare` scans them itself, so it can subtract the complete lists of
   cycle files and violations and cut only what it prints. A side read from
   a `--json` file keeps today's limit, and the output says so. The complete
   lists must include the cycles that exist only through lazy or unmarked
   type edges: they lower the score, and the report does not name their files
   today. This is issue 30, the first half of issue 15.
3. **Small clean-ups**: done, the languages counted in `lib.rs` and the names
   that clash (`build`, `playwright`) applied to one language only. The plan
   was: count the languages in the walk,
   and with them the files whose language has abstractness, so that
   `metrics.rs` stops importing `lang`; delete
   `Options::exclude_patterns`; hold the exclusion rule with a test (every
   default pattern of a language names one of its extensions or is on a
   short list of directory names agreed to be safe).
4. **Decide which Python imports the graph still misses**: done. The graph
   has the `__init__.py` of each parent package, for cycles and reachability
   only; package roots that no `pyproject.toml` names are found; a stub beside
   its module is left out.
5. **Let a resolver answer once.** `resolve` returns the file and whether the
   import takes it whole, in one call; `takes_whole` goes. Do this together
   with the two open decisions of issue 1 (what a file declares, and what an
   import of a package becomes), before Go or Java, so that the interface
   changes once.
6. **Read Rust** (issue 5). Then ascore scores itself, and its own check
   means something. Until then this document is the check.

## How we will know it worked

After step 1 a search for `use crate::metrics` in `boundaries.rs` and
`dead_code.rs` finds nothing. After step 2 the comparison above names `low/zz.ts`. After step 6, `ascore .` on this repository
reports `cycles: 0` over the files of `src/`, and the number is pinned in the
repository's own pull-request check.
