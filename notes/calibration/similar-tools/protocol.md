# Protocol: do the similar tools see what ascore sees?

Written on 21 December 2026, before any tool was run on any pull request. It
belongs to issue 60.

## The question

ascore is checked on merged pull requests whose effect is known from what
their authors said. A pull request that removes an import cycle must raise
the score, and one on documentation must leave it alone. How do the tools of
`../../similar-tools.md` do on the same pull requests?

## The tools

Each tool runs with its default settings, at the version that was timed for
issue 61 (`tools/speed/compare/install.sh`). A tool reads the languages its
README names.

Tools that give one number for the code base:

| Tool | Languages here | The number | Better is |
| --- | --- | --- | --- |
| ascore | TypeScript, Python, Rust | score, 0 to 10,000 | higher |
| sentrux | TypeScript, Python, Rust | quality, 0 to 10,000 | higher |
| architect | TypeScript, Python, Rust | score, 0 to 100 | higher |
| archy | Python | score, 0 to 1 | higher |
| pyscn | Python | health score, 0 to 100 | higher |
| fallow | TypeScript | health score, 0 to 100 | higher |
| trellis | TypeScript | its index, 0 to 100 | as the tool says |
| unknot | TypeScript | its knot index, and a grade from A to F | as the tool says |

Tools that count cycles and give no number for the architecture:

| Tool | Languages here |
| --- | --- |
| madge | TypeScript |
| dependency-cruiser | TypeScript |
| deslop-please | TypeScript, Python, Rust |
| codeint | TypeScript, Python, Rust |
| smackdebt | TypeScript, Python, Rust |

For these the number is the count of cycles the tool reports, and lower is
better. Where a tool of the first table also reports a count of cycles, that
count is recorded beside its number.

Not run: desloppify (a language model is part of its number), archkeel (it
checks a contract that must be written by hand), cargo-modules (one crate at
a time, and its cycles are between items), knip and skott (two more cycle
finders for TypeScript; madge and dependency-cruiser stand for them), and the
tools that only check rules you write.

Go is left out. The Go compiler refuses import cycles, so there is no set of
removed cycles to measure on.

## The sets

**Old sets.** The pull requests that chose ascore's rules, at the commits
recorded in the results of each: TypeScript `../pull-requests` (35 measured
that remove cycles, 23 on documentation and tests), Python `../python` (59
and 25), Rust `../rust` (92 and 32). ascore's rules were fitted to
these, so its result on them proves little.

**New set.** Collected for this comparison, before any tool is run on it, and
by the rules of the old sets:

- **A.** Merged pull requests whose title says that an import cycle or a
  circular dependency between files or modules is removed. For Rust the title
  must speak of modules or imports, not of crates. Left out by title:
  detectors and linters of cycles, cycles between packages of a monorepo or
  between crates, cycles in data (a graph, a schema, JSON) and not in imports.
- **C.** Merged pull requests whose title speaks of documentation.
- At most two from one repository. No repository that appears in any list of
  `notes/calibration/` or in `known-cleanups`. In A the pull request must
  change source files of the language outside tests; in C it must change
  none. At least 20 source files of the language before and after.
- The aim is 30 of A and 15 of C in each language, measured. The lists are
  longer, because some pull requests cannot be fetched.
- Nothing is left out after any tool's number is seen. ascore is not run on a
  candidate while the list is made.

**Reference cases.** The ten large clean-ups of `../known-cleanups/cases.md`,
TypeScript, each with a commit before and a commit after and with the effect
written down before ascore was measured on them. They are few and large, and
each has a public statement of what was done. Every tool is run on both
commits of each. The expectation for each case is the one already written in
`cases.md`: nine should get better, and the first, microsoft/TypeScript, is
there as a case where a reader of imports is expected to see it get worse.
ascore's formula was changed after these cases were measured, so they are an
old set for ascore and a new one for every other tool.

The conclusion rests on the new set. The old sets and the reference cases are
reported apart.

## What is recorded

For each pull request each tool runs on the tree before and on the tree
after: the parent of the merge and the merge, found as in
`../go/measure.py`. A run is limited to 600 seconds.

Each tool on each pull request gets one of four outcomes:

- **better**: the number moved the way that is better, by more than the
  margin below;
- **worse**: it moved the other way by more than the margin;
- **same**: it moved by the margin or less;
- **not read**: the tool failed, passed the limit or gave no number on either
  tree. These are counted and never dropped.

## The margin

A tool's number has moved when it changed by more than a quarter of one
percent of its scale. That is ascore's own margin of 25 points in 10,000,
given to every tool:

| Scale | Margin |
| --- | --- |
| 0 to 10,000 (ascore, sentrux) | 25 |
| 0 to 100 (architect, pyscn, fallow, trellis) | 0.25, so any change of a whole point is a move |
| 0 to 1 (archy) | 0.0025 |
| a grade, or a count of cycles or findings | none: any change is a move |

The count of pull requests where the number is exactly the same is reported
too, so the margin can be judged.

Two cases that the tools themselves raise, decided before the sets were
measured. unknot gives no grade and shows no index for a tree of fewer than
50 files: that is "not read". trellis gives an index of 0 when it finds no
file it reads, as in a tree of plain JavaScript: that number is taken as it
is, and the count of files it read is kept beside it.

Before the sets are measured, each tool is run twice on the same five trees
of each language. A tool whose number differs between two runs of the same
tree is named, and the difference is reported beside its results.

## What is expected

- A: the number gets better. For a counter of cycles, the count falls.
- C: the number stays the same.

For each tool and each set the report gives better, same, worse and not read,
as counts. No single score is made of them. Two ratios are given for reading:
in A, better among those read; in C, same among those read.

## Do the tools agree?

The second question, apart from who is right: do the tools show the same
trend? If they do, the choice between them is a choice of speed and of what
else they report.

For every pair of tools that read the same language, over the pull requests
of A and the reference cases that both read: on how many the two moved the
same way (both better, both worse or both same), and on how many they moved
opposite ways (one better, one worse). Given as counts, with ascore against
each other tool first. The pull requests of C are left out of this table:
there "same" is expected of everyone, and it would make any two tools look
alike.

No threshold is set for "the tools agree". The counts are reported and read.

## What this does not show

- The sets are about import cycles. A tool that weighs complexity,
  duplication or dead code may be right about what it measures and still not
  move here. This is said beside each result.
- A title names the obvious cases. Some pull requests of A do not remove a
  cycle that a reader of static imports can see, and some of C touch code.
- The tools run on a tree as cloned, with no dependencies installed. A tool
  that resolves imports through `node_modules` or an installed package sees
  less than it would on a developer's machine.

## After the measurement

Added on 22 December 2026, when the numbers existed. Everything above is as it
was written before, but for its date, which first said 22 December. This is what it did not foresee.

- **ascore gives no score for some trees.** It does so when fewer than half of
  the scanned files import another scanned file or are imported by one.
  `measure.py` wrote such a run as `ok` with no number, and `analyze.py` counts
  it as "not read". It happened on 1 of the 10 reference cases
  (microsoft/TypeScript, the tree before), on 15 of the 201 new pull requests
  and on 7 of the 265 old ones. Three of the 15 have fewer than 20 source files
  and are left out anyway.
- **unknot's index has no upper end.** The table of margins needs a scale and
  does not cover it. `analyze.py` counts any change of the index as a move.
- **The table of each reference case is new.** It was added to `analyze.py`
  after the numbers existed. It uses the same rules as the other tables.
- **The check that a tool gives the same number twice was smaller.** It was run
  on 18 trees of 9 pull requests, not on five trees of each language. No tool
  differed.
- **One old pull request is gone.** The repository dariodaddamio/concordia is
  no longer on GitHub, so 91 pull requests of the old Rust set A were measured
  and not 92. In all, 476 of 477 were.

- **madge was measured twice.** The first run told it to read `.ts` and `.js`
  files only, so a cycle between two `.tsx` files did not exist for it. A
  review found this after the tables were made. madge was run again on every
  TypeScript tree with all eight extensions that `measure.py` counts as
  source, and its first lines were replaced. Its count of cycles changed on 37
  of 270 trees. Its direction changed on one pull request, in the old set,
  where "better" went from 19 to 20 of 35; no row of the new set or of the
  reference cases changed.

Why tools did not read a tree. The counts are of trees, over the new set, the
old sets and the reference cases together, before the rule of 20 source files.
The causes were not looked into further than the message of the tool.

| Tool | Trees | What happened |
| --- | ---: | --- |
| deslop-please | 54 | says that it found no workspace |
| deslop-please | 5 | passed 600 seconds |
| deslop-please | 1 | stack overflow |
| archy | 48 | refuses a repository with several packages, and asks to be run on each |
| archy | 2 | refuses more than 10,000 modules |
| ascore | 44 | gives no score, as said above |
| unknot | 20 | does not grade fewer than 50 files |
| unknot | 10 | aborted with exit code -6. This is taken for running out of memory, as on microsoft/vscode in issue 61; the part of the message that was kept does not say it |
| architect | 8 | passed 600 seconds |
| pyscn | 7 | passed 600 seconds |
| dependency-cruiser | 4 | failed; two are microsoft/TypeScript, on a compiler test file |
| fallow | 4 | failed: two on a workspace pattern that matches folders with no `package.json`, two with SIGABRT |
| madge | 4 | printed something that is not JSON |
| sentrux | 3 | passed 600 seconds |
| trellis | 2 | failed on both trees of microsoft/TypeScript |

codeint and smackdebt read every tree.
