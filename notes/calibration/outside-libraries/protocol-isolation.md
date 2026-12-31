# Protocol: how much of the code stands clear of outside libraries

Written on 30 December 2026, after the exposure measure of
`protocol-exposure.md` fell (`exposure/results.md`) and before anything below
was measured.

## What two falls taught

1. **A split of a module changes no build.** Packages that stayed behind in
   five real splits were taken with `go get` before and after. The user built
   the same modules both times. Only the graph from which versions are chosen
   shrank, and the count of libraries a module carries does not follow the
   size of that graph. So what a module carries and a package does not need
   is left out of the measure. The commit that started this, `a0dfb23a` of
   client-go, will not move the number, and that is meant.
2. **What a package needs is sound.** With needs alone, a commit that gave a
   package a library or took one away moved the number the right way in 11 of
   11, the number did not follow the count of libraries (−0.41) and did not
   repeat `coupling` (0.01).
3. **A mean over packages depends on how the code is cut.** Ten empty
   packages raised it, a package cut in two lowered it, two merged raised it.
4. **The name of a module is a poor unit.** Six modules of one project
   counted as six libraries.

## The problem, stated a third time

The principle is an old one: code that depends on an outside library is
harder to test, to move and to keep, so a library should be used in few
places and the rest of the code should stand clear of it.

- The **weight** of a package, `s(p)`, is the number of lines in its counted
  files. Blank lines count; it is the plain line count.
- `needed(p)` is as before: the outside libraries that `p` imports, and those
  that the packages of the tree it imports need, along the imports.
- A **library** is a repository. For `github.com`, `gitlab.com` and
  `bitbucket.org` it is the first three elements of the import path. For
  other hosts it is the longest module path in the `require` lines of the
  file's `go.mod` that starts the import path, or the first three elements
  when there is none. `go.mod` is used for this and for nothing else.
- All packages count. Files are read as in `protocol.md`.

The number is the mean over the lines of code of a falling function of what
the line's package needs:

    x = Σ s(p) · g(|needed(p)|) / Σ s(p),   g(0) = 1

A tree with no outside library has `x = 1`. A tree with no Go code is not
measured.

## The properties, with their proofs

1. **Monotone.** Keep the code where it is. If no `needed(p)` grows, `x` does
   not fall, and if one shrinks to fewer libraries, `x` does not fall. Proof:
   `g` falls and the weights are fixed.
2. **The cut does not matter.** Cut a package in two that need what it
   needed, or merge two that need the same: `x` stays. Add a package with no
   lines of its own to speak of: `x` moves by no more than its share of the
   lines. Proof: `x` is a sum over lines, and a line keeps its value when its
   package is cut or merged without a change of what it needs.
3. **New code pulls `x` towards its own value**, in proportion to its lines.
   Deleting code does the same in reverse. Every part of the score has this
   property, and it is accepted: a tree is judged by the share of its code,
   not by the amount.

Known and accepted, because no reader of sources can tell: code copied into
the tree in place of a library raises `x`, and a library that brings twenty
others counts as one.

The checker tries to break the three, and looks again for moves that they
allow and a reader would call wrong.

## The candidates

- **R**: `g(n) = 1 / (1 + n)`.
- **L**: `g(n) = 1 / (1 + log2(1 + n))`.
- **P**: `g(0) = 1` and `g(n) = 0` otherwise: the share of the code that needs
  no outside library at all.

## The data

- **Old sets**, for a first look and not for the decision: every pair of the
  three earlier runs. Named cases: EdgeSync 23, go-rapidsnark 15 and
  datachainlab/cross 39 should rise, lefthook 813 should not fall,
  confluent-kafka-go `d98c1432` should fall, `a0dfb23a` should stay.
- **New sets**, which decide. Merged pull requests in Go repositories, none
  from a repository of any earlier list, at most two from one repository, at
  least 20 Go files before and after, chosen before anything is measured and
  not left out afterwards:
  - **E**: the title says that code is decoupled from a named third-party
    library, that the library is put behind an interface or an adapter, or
    that its use is moved out of a core package.
  - **B4**: the title says that a third-party library is removed or replaced.
  - **C4**: documentation, from repositories with at least 1000 stars.
- **S3**, not chosen by title: ten Go repositories with at least 1000 stars,
  none of them in an earlier list, five libraries and five programs, and the
  last 30 commits of each without merges.

## What counts as success

1. C4: `x` stays the same in at least nine of ten, and never moves by more
   than 0.01.
2. E: `x` rises in at least half and falls in at most one of ten.
3. B4: `x` rises in at least half and falls in at most one of ten.
4. S3, the commits in which no `needed(p)` changes for any package that is in
   both trees: none moves `x` by more than 0.01.
5. S3, the other commits: the checker writes from the diff what the commit
   did and which direction it deserves, before he looks at `x`. In at least
   nine of ten the direction is the deserved one.
6. The scale, over the repositories of C4 and S3, one tree each: at least
   half have `x` between 0.1 and 0.9, the distance between the quartiles is at
   least 0.15, the rank correlation with the number of outside libraries is
   weaker than 0.8 in size, and with ascore's `coupling` weaker than 0.5.

The candidate is the one that meets all six. If several do, the one with the
widest distance between the quartiles. If none does, that is the result. No candidate is changed after its
numbers are seen without the change and the reason being written down, and a
changed candidate is tested on pull requests it has not seen.
