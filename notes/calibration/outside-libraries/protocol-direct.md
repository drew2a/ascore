# Protocol: how many packages touch an outside library

Written on 30 December 2026, after the measure of `protocol-isolation.md`
fell (`isolation/results.md`) and before anything below was measured.

## What three falls taught

1. What a module carries and a package does not need changes no build
   (`exposure/results.md`). It stays out.
2. **People isolate a library by its direct imports.** In the pull requests
   whose title says a library was put behind a wrapper, packages stop
   importing it and import a package of the tree. Followed along the imports
   of the tree they still need it, so a measure of needs saw nothing
   (Ethernal-Tech/blade-legacy 112: 13 packages drop the import, no need
   changes).
3. **Lines are noise.** A regenerated table moved the number by 0.025, and in
   17 of 32 rises no need had changed.
4. A generated mock of a wrapped client needs everything the client needs.
   Followed along the tree, it pulled the number down in the very pull
   requests that did the isolating.

## The problem, stated a fourth time

A library is isolated when few packages name it. So count what a package
imports itself and nothing else.

- `d(p)` is the number of outside libraries that the files of package `p`
  import directly. A library is a repository, as in `protocol-isolation.md`.
- All packages count. Files are read as in `protocol.md`.
- The number is a mean of a falling function of `d`:

      x = Σ s(p) · g(d(p)) / Σ s(p),   g(0) = 1

A tree with no outside library has `x = 1`. A tree with no Go code is not
measured.

## The candidates

Two weights and two functions:

- The weight `s(p)` is 1 for every package (**K**), as a node of ascore's
  graph, or the number of counted files of the package (**F**).
- **R**: `g(d) = 1 / (1 + d)`. **P**: `g(0) = 1`, otherwise 0: the share that
  imports no outside library.

They are named RK, RF, PK and PF.

## The properties

1. **Monotone.** Keep the packages and their files. An import of an outside
   library that goes never lowers `x`, and one that comes never raises it.
   Proof: `g` falls and the weights are fixed.
2. **Local.** An import between two packages of the tree changes nothing.
   Only the package whose own imports change moves, so one import moves `x` by
   at most the weight of one package.
3. **A new package pulls `x` towards its own value.** Accepted, as in every
   part of the score.
4. **A wrapper.** `k` packages stop importing a library and import a new
   package that imports it. This is not proved to raise `x`: the `k` gain,
   and the new package joins the mean with a value of its own. The checker
   works the exact condition out for each candidate and says in which real
   cases it fails.

Known and accepted:

- With K the number depends on how the code is cut into packages. The package
  is the node of every part of ascore's score for Go, so this part is no
  different. F is there to show whether a weight by files does better.
- Use of a library that moves from a package with few libraries to one with
  many raises `x`. That is the principle, not a fault.
- Code copied into the tree in place of a library raises `x`, and a library
  that brings twenty others counts as one.
- A split of a module is not seen.

## The data, in two stages

**Stage 1, a first look.** The sets of `isolation/`: E, B4, C4 and S3, and
the named cases of the earlier runs. Their clones are kept. If with every
candidate E rises in fewer than half or falls in more than one of five, the
check stops here, and that is the result.

**Stage 2, which decides.** New sets, none from a repository of any earlier
list, at most two from one repository, at least 20 Go files before and after,
chosen before anything is measured and not left out afterwards: **E2**
(isolation of a named third-party library, as E), **B5** (a third-party
library removed or replaced), **C5** (documentation, at least 1000 stars),
and **S4** (ten repositories with at least 1000 stars, five libraries and
five programs, the last 30 commits of each without merges).

## What counts as success, on stage 2

1. C5: `x` stays the same in at least nine of ten, and never moves by more
   than 0.01.
2. E2: `x` rises in at least half, and at least twice as often as it falls.
3. B5: `x` rises in at least half, and at least three times as often as it
   falls.
4. S4, the commits in which no package changes its `d` and no package comes
   or goes: `x` stays. Those in which packages only come or go: none moves
   `x` by more than 0.01.
5. S4, the other commits: the checker writes from the diff what the commit
   did and which direction it deserves, before he looks at `x`. In at least
   nine of ten the direction is the deserved one.
6. The scale, over the repositories of C5 and S4, one tree each: at least
   half have `x` between 0.1 and 0.9, the distance between the quartiles is
   at least 0.15, the rank correlation with the number of outside libraries
   is weaker than 0.8 in size, and with each of ascore's `coupling` and
   `fan_out` weaker than 0.5.

The candidate is the one that meets all six. If several do, the one with the
best ratio of rises to falls in E2. If none does, that is the result. No
candidate is changed after its numbers are seen without the change and the
reason being written down, and a changed candidate is tested on pull requests
it has not seen.
