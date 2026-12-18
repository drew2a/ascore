# Go edges against `go list`

Run on 18 December 2026 with Go 1.27.5 (`GOTOOLCHAIN=local`), one platform
(macOS, arm64). The method is section 1 of `../protocol.md`. The script is
`compare.py`.

The node of the Go graph is the package: the files of a directory that
declare its package name are one node, named `<directory>/*.go`. A file that
is not in the package of its directory (a `package main` generator beside a
real package, a file without a package clause) stays a node under its own
path. It imports and is never imported.

The comparison is between packages. The reference is `go list -e -json ./...`
run in every module of the clone: an edge from the directory of each package
to the directory of each package in its `Imports` (through `ImportMap`) that
is in the tree. `Imports` covers `GoFiles` and `CgoFiles` only. Packages
without such files are left out. A reference edge is comparable when both of
its directories are package nodes of ascore. The sample is 30 extra edges
(edges ascore has and the reference lacks) evenly spaced through the sorted
list, all of them when there are fewer. The script classifies each: (a) the
import stands only in files the Go tool ignores on this platform, or the
importing or the target package has only such files, or is not listed because
every file has a `//go:build` line; (b) another named reason; (c) a mistake
of ascore. `fileimports.go` reads the imports of the ignored files for
class (a). No module was skipped.

| Repository | Commit | Packages ascore | Packages reference | Reference edges | Found | Percent | Extra | Sample a | Sample b | Sample c | Single-file nodes |
|---|---|---|---|---|---|---|---|---|---|---|---|
| gin-gonic/gin | c46982b | 7 | 7 | 11 | 11 | 100.00 | 0 | 0 | 0 | 0 | 0 |
| spf13/cobra | 27be414 | 2 | 2 | 1 | 1 | 100.00 | 0 | 0 | 0 | 0 | 0 |
| hashicorp/terraform | ff79b3b | 182 | 191 | 1025 | 1025 | 100.00 | 0 | 0 | 0 | 0 | 0 |
| prometheus/prometheus | e4a0707 | 122 | 120 | 538 | 538 | 100.00 | 1 | 1 | 0 | 0 | 0 |
| etcd-io/etcd | 6f9bc38 | 137 | 169 | 443 | 441 | 99.55 | 1 | 1 | 0 | 0 | 3 |
| golang/tools | d3d3fb0 | 306 | 313 | 1216 | 1216 | 100.00 | 0 | 0 | 0 | 0 | 35 |
| kubernetes/kubernetes | c8f255a4 | 2780 | 3030 | 21450 | 19835 | 92.47 | 163 | 30 | 0 | 0 | 0 |
| cockroachdb/cockroach | 11147ab5 | 1444 | 1306 | 12425 | 12413 | 99.90 | 178 | 30 | 0 | 0 | 1 |

Every sampled extra edge is explained by a build constraint: the Go tool
ignores the file that holds the import, and ascore reads every file.

## Missing edges

All 1629 missing edges (2 in etcd, 1615 in kubernetes, 12 in cockroach) have
the same cause: every file that holds the import is generated and matches a
built-in exclusion of ascore (`*.pb.go`, `zz_generated*.go`,
`*_generated.go`). A script checked this for each missing edge. For example,
`api/etcdserverpb` imports `api/authpb` only in `rpc.pb.go`. This is by
design, but a package of mostly generated code gets few edges.

## What was wrong in the reader

The numbers in this section and in the next one are file edges, from the earlier reader whose node was a file.

- Before the fix, golang/tools found 17777 of 17796 reference edges (99.89 %).
  A directory with one real file and one `package main` file behind
  `//go:build ignore` has two packages with one file each. The tie went to
  the name that sorts first, `main`, so the real package got no edges. On a
  tie, the name of the directory now wins. The other seven repositories were
  at 100 % before and after.

## Fixed after the first comparison

A review found six more mistakes. A rerun after them, at the same commits,
moved only kubernetes: four files that start with `_`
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

- `ascore --edges` prints the nodes (packages for Go, files for the other
  languages) and the edges between them as JSON. The comparison needs it, and so may a user who wants to see the
  graph.

## What is left as a limit

- The reference is one platform. Edges of files for other systems and of
  files behind a tag are in ascore and not in the reference. By design.
- ascore skips generated files (`*.pb.go`, `zz_generated*.go`, `*_generated.go`,
  `*_gen.go`, `*.gen.go`). Edges that exist only in such files are in the
  reference and not in ascore. By design.
- A package whose files are split between two names with the same count, and
  neither is the name of the directory, still goes to the name that sorts
  first.
- The first run on cockroachdb/cockroach, started together with five others,
  failed once on empty input; the single run after it finished in 13 seconds.
  `go list` finished on every repository, so none was recorded as too slow.
