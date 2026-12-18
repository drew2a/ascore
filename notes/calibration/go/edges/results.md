# Go edges against `go list`

Run on 18 December 2026 with Go 1.27.5 (`GOTOOLCHAIN=local`), one platform
(macOS, arm64). The method is section 1 of `../protocol.md`. The script is
`compare.py`; it reads each file's imports with `fileimports.go`, which uses
the Go parser. The edges of ascore come from `ascore --edges`.

The table is the run after the fix below. Edges are between Go files that
ascore scans. "Sample" is 30 extra edges evenly spaced through the sorted
list (all of them when there are fewer than 30). No module was skipped.

| Repository | Commit | Files scanned | Files in reference | Reference edges | Found | Percent | Extra edges | Sample: constraint | Sample: other ignored file | Sample: mistake |
|---|---|---|---|---|---|---|---|---|---|---|
| gin-gonic/gin | c46982b | 58 | 53 | 112 | 112 | 100.00 | 16 | 16 | 0 | 0 |
| spf13/cobra | 27be414 | 19 | 18 | 65 | 65 | 100.00 | 5 | 5 | 0 | 0 |
| hashicorp/terraform | ff79b3b | 1340 | 1359 | 74187 | 74187 | 100.00 | 171 | 30 | 0 | 0 |
| prometheus/prometheus | e4a0707 | 465 | 435 | 5400 | 5400 | 100.00 | 817 | 30 | 0 | 0 |
| etcd-io/etcd | 6f9bc38 | 590 | 657 | 6185 | 6185 | 100.00 | 341 | 30 | 0 | 0 |
| golang/tools | d3d3fb0 | 976 | 948 | 17796 | 17796 | 100.00 | 432 | 30 | 0 | 0 |
| kubernetes/kubernetes | c8f255a4 | 8072 | 9980 | 220892 | 220892 | 100.00 | 5699 | 30 | 0 | 0 |
| cockroachdb/cockroach | 11147ab5 | 5870 | 5954 | 459762 | 459762 | 100.00 | 14115 | 30 | 0 | 0 |

Every sampled extra edge has a file behind a build constraint at one end
(`//go:build` line, or a name such as `_windows.go`): the Go tool lists it
under `IgnoredGoFiles`, or drops a package that has only such files. That
matches the design: ascore reads every file.

## What was wrong in the reader

- Before the fix, golang/tools found 17777 of 17796 reference edges (99.89 %).
  A directory with one real file and one `package main` file behind
  `//go:build ignore` has two packages with one file each. The tie went to
  the name that sorts first, `main`, so the real package got no edges. On a
  tie, the name of the directory now wins. The other seven repositories were
  at 100 % before and after.

## Fixed after the first comparison

A review found six more mistakes. The table above is from a rerun after them,
at the same commits. Only kubernetes moved: four files that start with `_`
are no longer scanned.

- `ascore findings` and `compare` saw one file of an imported package, while
  the score counted all of them.
- With two `go.mod` files of one module path, the import led to the first in
  path order. The importer's own module now wins, then the shallowest.
- Generator files of `package main` that outnumbered the real package took
  its imports. `main` is now the package only when no file declares another name.
- With `entries`, a file that shares a package with an entry was reported
  unreachable, and its exports unused. Files of one package now count as
  reached together, and as using each other.
- With `--include-tests`, a `_test.go` file of the package's own name became a
  target of its imports. Test files are never members of a package.
- Files and directories that start with `_` are skipped, as the Go tool does.

## Added to the tool

- `ascore --edges` prints the scanned files and the edges between them as
  JSON. The comparison needs it, and so may a user who wants to see the graph.

## What is left as a limit

- The reference is one platform. Edges of files for other systems and of
  files behind a tag are in ascore and not in the reference. By design.
- A package whose files are split between two names with the same count, and
  neither is the name of the directory, still goes to the name that sorts
  first.
- The first run on cockroachdb/cockroach, started together with five others,
  failed once on empty input; the single run after it finished in 13 seconds.
  `go list` finished on every repository, so none was recorded as too slow.
