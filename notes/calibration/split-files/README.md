# Files that hold several modules

The records of issue 51. Read `protocol.md` first: the question, the rules and
the result. The finding was not built. The examples can serve other work.

## Examples to use again

- `splits.jsonl`: 713 files that people split, one to a line. 589 come from
  repositories a year apart and 124 from pull requests. Each has the repository,
  the old path, and which names went to which file. The paths are those of the
  two trees compared. `eligible` says whether the rule of issue 51 looks at it.
- `year-commits.tsv`: 779 trees of well-known repositories in four Decembers,
  2023 to 2026: repository, date, short commit, number of source files.
- `list.tsv`: 220 pull requests whose title says that something is split, marked
  `S` (a split was confirmed in 113 of the 218 measured), and 44 about
  documentation or tests, marked `C`. Ten of the `S` titles speak of tests or
  documents, which the definition does not look at.
- `judge-key.json`: 120 files with the verdict of a blind judge.

The splits were found by a program, not checked one by one. The definition is
the function `splits` in `rule.py`.

Half of the repositories chose the rules and the other half tested them. The
function `half` in `analyze.py` says which is which. Both halves have now been
seen, so a new rule about splitting files needs new repositories for its test.

## The large part

The scripts read what `ascore facts` printed for every tree: the declarations
of each file, their uses of each other, and the names each import takes. That
is 335 MB and is not in git. To make it again, apply `experiment.patch` to
ascore 0.7.0, build it, copy `year-repos.json` into the scratch folder, and run
`year.py` and `prs.py`. Without that file `year.py` takes today's most starred
repositories, which are not the same.
