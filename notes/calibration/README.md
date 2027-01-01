# Calibration data: the register

What ascore has been measured on, and where it lies. Look here before you
collect new repositories. The story of each run is in `../journal.md`.

## Material to use again

Every set names public repositories and commits, so the trees can be fetched
again.

| What you need | Where | What is in it | Already used for |
| --- | --- | --- | --- |
| Pull requests that remove dependency cycles, TypeScript | `pull-requests/listA.tsv` | 36, by title; commits in `results-score-version-4.csv` | score versions 3 and 4 |
| Pull requests that claim a more modular structure, TypeScript | `pull-requests/listB.tsv` | 27, by title; commits in the same file | score versions 3 and 4 |
| Pull requests that should change nothing, TypeScript | `pull-requests/listC.tsv` | 24 on documentation and tests; commits in the same file | score versions 3 and 4 |
| Pull requests that remove import cycles, Python | `python/listA.tsv` | 60, by title; commits in `python/results.csv` | the Python rules, score versions 5 and 6 |
| Pull requests that should change nothing, Python | `python/listC.tsv` | 26; commits in the same file | the Python rules |
| Pull requests that break cycles between modules, Rust | `rust/listA.tsv` | 111 by title, 92 measured; commits in `rust/results.csv` | the Rust rules |
| Pull requests about documentation, Rust | `rust/listC.tsv` | 45, 32 measured; four of them changed imports too | the Rust rules |
| Pull requests that remove a dependency between packages, Go | `go/listA.tsv` | 117 by title, 86 measured; commits in `go/results.csv` | the Go rules |
| Pull requests about documentation, Go | `go/listC.tsv` | 45, 42 measured; eight of them change Go code too | the Go rules |
| Edges of Go repositories against `go list` | `go/edges/` | 8 repositories at one commit each; the script and the counts, between packages | the Go rules |
| Large clean-ups with a known date, TypeScript | `known-cleanups/cases.json`, `cases.md` | 10 repositories, with the expectation written before the measurement | score version 4, the charts in `docs/trends` |
| Large clean-ups with a known date, Python | `python/cleanup-charts/` | 5 repositories by month; the pull requests are in the journal, 16 December | the Python charts |
| Files that people split, with where each name went | `split-files/splits.jsonl` | 713 | issue 51 |
| Pull requests whose title says a file is split | `split-files/list.tsv` | 220, and 44 controls | issue 51 |
| Popular repositories a year apart | `split-files/year-commits.tsv` | 779 trees of 200 repositories, December 2023 to 2026 | issue 51 |
| Files judged to hold one subject or several | `split-files/judge-key.json` | 120, judged by Claude Sonnet | issue 51 |
| Pull requests that remove import cycles or change only documentation, for comparing tools; TypeScript, Python, Rust | `similar-tools/new/*.tsv` | 201 by title: 45 and 22 in each language, 189 with at least 20 source files; commits in `similar-tools/results/new.jsonl` | ascore beside twelve similar tools (issue 60); no rule of ascore was chosen on it |
| The most starred TypeScript and Python repositories, one tree each December from 2023 to 2026 | `agents-pilot/trees.tsv` | 200 repositories, 777 trees, 140 repositories kept; measured with ascore 0.7.0 | A first look at whether the score fell as coding agents came; no rule of ascore was chosen on it |
| Pull requests that move code to a Go module of its own, remove a third-party library, or put one behind a wrapper; documentation; and the last commits of popular repositories, Go | `outside-libraries/`: the `list*.tsv` of the folder and of `excess/`, `exposure/`, `isolation/`, `direct/`, `decay/` | Six runs, each on repositories the others did not use; the counts and the commits are in the `results.md` and `results.csv` of each folder | Five ways to give outside libraries a part in the score, computed by scripts and not by ascore. All five fell. A new measure of this kind needs repositories that are in none of these lists |
| Every pull request of the four language sets above, measured again with one build | `yardstick/reports.jsonl`; the edges of each tree are outside git, and `yardstick/measure.py` fetches them again | 417 pull requests, 834 trees, ascore 0.10.0; the protocol and the tables are in the folder | Each part of the score beside the counts of files and edges (issues 108 and 113); no rule of ascore was chosen on it |

Elsewhere in the repository:

- `tests/fixtures/`: small trees for the tests. `golden` and `python-golden`
  pin a score.
- `tools/speed/budgets.tsv`: the repositories that every pull request is timed on.
- `tools/speed/compare/`: the scripts that time ascore beside fifteen similar
  tools on those repositories, and the results of each run.

## Before you use a set

- **A set that chose a rule cannot test it.** The last column says what each set
  has already decided. A new rule needs repositories that it has not seen.
- **Write the expectation and the threshold down first.**
  `split-files/protocol.md` is an example.
- **Titles choose the obvious cases.** Check the result on a set that was not
  chosen by title as well.
- **Show changes only.** The data hold the absolute scores of other people's
  repositories. The README and `docs/` do not.

## Records of single runs

`formula/`, `depth-experiment/`, `type-imports/` and `cleanup-charts/` hold
what was computed on the sets above.

The scripts are kept as a record of what was run. Most do not run from a clean
checkout: they read clones and older builds of ascore from a folder named
`scratch`, which is not kept. The scripts in `split-files/` take their folder
as an argument, and its README says how to fill it.

## Adding a set

Add a line to the table in the same pull request: what it is, where it lies,
how many, and what it was used for. Keep full commit hashes and say how the
examples were chosen.
