# Protocol: does a count of outside libraries see a module split?

Written on 30 December 2026, before any pull request was measured. One commit
was looked at first, and it is the reason for the question. It is named below
and it is not part of any set.

## The question

ascore scores the imports between the files of a tree. It counts the imports
of outside libraries and does nothing else with them. So it does not see a
change that many maintainers call architecture: moving the code that needs
heavy libraries into a Go module of its own, so that whoever imports the main
module no longer gets them.

The commit that raised it is `a0dfb23a` of gitlab.com/gitlab-org/api/client-go,
"fix: decrease the number of the library dependencies". It gave `config` and
the GraphQL tests their own `go.mod`. The `require` list of the root module
went from 15 direct lines to 7. No import in any source file changed, and the
score stayed the same.

Can a measure read from the sources and the `go.mod` files see such a change,
and stay still when nothing of the kind happens?

## The measure under test

It is computed by `footprint.py` in this folder, not by ascore. Go only.

- A **module** is a directory with a `go.mod`. A Go file belongs to the
  nearest module above it. A file with no module above it is left out.
- The files are those ascore scans: no `*_test.go`, no generated files
  (`*.pb.go`, `*_gen.go`, `*.gen.go`, `zz_generated*.go`, `*_generated.go`),
  nothing under `testdata` or `vendor`, no name that starts with `_` or `.`.
- An import is of an **outside library** when the first element of its path
  has a dot, which the standard library never has, and no module of the tree
  owns the path.
- The library is named by the longest module path in the `require` lines of
  the file's own `go.mod` that starts the import path. When no line does, it
  is the first three elements of the path.
- The **footprint** of a tree is the mean, over its files, of the number of
  outside libraries that the file's module imports. With one module it is the
  number of outside libraries of the tree. It falls when a library leaves the
  code, and when the code that needs a library moves to a module where few
  files live.

The footprint is not divided by the number of libraries in the tree. A
measure that is would improve when a small module with libraries of its own is
added.

## The sets

All are merged pull requests in Go repositories, at most three from one
repository, with at least 20 Go files before and after. None is left out after
its footprint is seen.

- **A.** The title says that code is moved to a Go module of its own, or that
  a module is split, to carry fewer dependencies.
- **B.** The title says that a third-party library is removed or replaced by
  the standard library. Changes that touch `go.mod` only are left out by the
  files they change, not by the title.
- **C.** Documentation. This is `../go/listC.tsv`, which was collected for the
  Go rules. It chose nothing about this measure.
- **D.** Not chosen by title: every commit by one author, Oleksandr Redko, in
  gitlab-org/api/client-go (63) and gitlab-org/cli (12), without merges. They
  are clean-ups of tests, comments and lint findings, with the commit above
  among them.

## What counts as success

1. C: the footprint stays the same in at least nine of ten.
2. A: the footprint falls in at least two of three, and rises in at most one
   of ten.
3. B: the footprint falls in at least half, and falls at least twice as often
   as it rises.
4. D: the footprint falls in `a0dfb23a` and moves in at most 3 of the other 74.

The results also say in how many trees of A, B and C there is more than one
module. A measure that only a few repositories can move is worth a line in
the report and no weight in the score.

If a condition fails, the cases are read one by one before anything is
decided. Nothing in the measure is changed to make a number pass without the
change and the reason being written in the results.
