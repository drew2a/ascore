# Architecture overview — how ascore is built, where the structure costs us, and the steps to fix it

Written 2026-12-15, after Python was added as the second language, from a
mechanical map of the repository: which module imports which, how often each
file changed, how large each is. The map is facts; the reading of it and the
steps are a judgement.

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

1. **The report and the formula live in one file, and that makes two import
   cycles.** `metrics.rs` (660 lines, the largest file and the one changed
   most often, in 6 of 31 commits) holds the report's types (`Counts`,
   `Offenders`, `Findings`), the weights, and five of the metric
   computations. `boundaries.rs` and `dead_code.rs` compute the other two
   metrics; they import the report types from `metrics.rs`, and `metrics.rs`
   imports them to call them. A tool that fails pull requests for import
   cycles has two of its own. Rust allows cycles between modules of one
   crate, so nothing breaks, but ascore would not pass its own check.

2. **ascore cannot read itself.** Its pull-request check runs on this
   repository and scans 16 files: the TypeScript demo and the Python
   calibration scripts. None of them is ascore. The cycles above were found
   by reading, not by the tool.

3. **The language interface still has the shape of TypeScript.** `Import`
   carries `unused_as_value` and the name `default`, which only TypeScript
   uses. Python needed something the interface could not say: `from a import
   b` is a module or a name, and only the resolver knows which. It is carried
   by writing `a:b` into the specifier string and by a second trait method,
   `takes_whole`, that resolves the same import again. Two languages fit with
   one such patch. Go and Java resolve by what a file declares, not by its
   path, and an import there names a package of many files; the interface
   has no place for either yet.

4. **A rule held by a comment.** The default exclusions of all languages are
   pooled and applied to every file. A Python pattern such as `env` would
   hide `src/env/` in a TypeScript project and move its score. Today only a
   comment on the trait forbids such a pattern.

5. **The scoring half looks at file extensions.** `counts.languages` is
   computed in `metrics.rs` by asking `lang` which language owns each path.
   It is the one place where scoring reaches into the reading half. The walk
   already knows the answer.

6. **Small crossings.** `lang` imports `graph` for one enum (`EdgeKind`),
   `config` imports `lang` for the exclusion lists, `resolve` imports `scan`
   for the `Tree` type. None is a cycle. Each is a type that sits one module
   away from where it is used.

What is fine and should be left alone: the pipeline is linear and reads top
to bottom in `lib.rs`; the graph is a plain value with no behaviour hidden in
it; the tests are as large as the source and pin a golden score, determinism
and every resolution rule; `compare` depends on the report alone.

## The steps

Each is one small pull request. The mechanical ones come first.

1. **Move the report types into `report.rs`.** `Report`, `Counts`,
   `Offenders`, `Findings` and their parts leave `metrics.rs`. `metrics`,
   `boundaries`, `dead_code` and `compare` import them from there. Both
   cycles go, and `metrics.rs` keeps the formula only. Mechanical; the JSON
   does not change, and the golden tests hold it.
2. **Count the languages in the walk**, and hand the count to the report.
   `metrics.rs` stops importing `lang`. Small.
3. **Hold the exclusion rule with a test**: every default pattern of a
   language names one of its extensions or is on a short list of directory
   names agreed to be safe. Small.
4. **Let a resolver answer once.** `resolve` returns the file and whether the
   import takes it whole, in one call; `takes_whole` goes. Do this together
   with the two open decisions of issue 1 (what a file declares, and what an
   import of a package becomes), before Go or Java, so that the interface
   changes once.
5. **Read Rust** (issue 5). Then ascore scores itself, and its own check
   means something. Until then this document is the check.

## How we will know it worked

After step 1 a search for `use crate::metrics` in `boundaries.rs` and
`dead_code.rs` finds nothing. After step 5, `ascore .` on this repository
reports `cycles: 0` over the files of `src/`, and the number is pinned in the
repository's own pull-request check.
