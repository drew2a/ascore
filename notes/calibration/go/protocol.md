# Protocol: what does the score see in Go?

Written on 18 December 2026, before any pull request was measured and before
the edges were compared with the Go tool. It belongs to issue 4.

## The questions

Go has no import cycles: the compiler refuses them. So the question asked of
Python and Rust, whether the score sees a cycle removed, cannot be asked here.
Three others can.

1. Does ascore read the same imports as the Go tool?
2. Does the score stay still when a pull request changes no code?
3. When people say they remove a dependency between packages, does the score
   rise?

## The rules under test

- A node is a file. An import of a package is an edge to every scanned file
  of that package.
- Uses inside one package are not seen.
- Module paths come from the `go.mod` files of the tree, and `replace`
  directives that point into the tree are followed.
- Build constraints are ignored: every file counts.
- The formula is that of score version 7, unchanged.

## 1. The edges

The reference is `go list -json ./...`, run in every module of the tree. It
gives, for each package, its Go files and the packages it imports. From it
follow the edges ascore should have: one from each file to every file of each
imported package that lies in the tree.

`go list` reads one platform and obeys build constraints, and ascore reads
every file. So the comparison is in two parts:

- Every edge of the reference, between files that ascore scans, must be an
  edge of ascore: at least 99 % in each repository.
- Of the edges that ascore has and the reference has not, a sample of 30 in
  each repository is read. Each must be explained by a build constraint, by a
  file the Go tool ignores, or by a file that `go list` gives under another
  field (`IgnoredGoFiles`, `CgoFiles`). An edge with no such cause is a
  mistake of the reader.

The repositories, chosen before the run: gin-gonic/gin, spf13/cobra,
hashicorp/terraform, prometheus/prometheus, etcd-io/etcd, golang/tools,
kubernetes/kubernetes, cockroachdb/cockroach. They include a single module,
nested modules, a workspace and `replace` directives.

## 2 and 3. The pull requests

- **A.** Merged pull requests in Go repositories whose title says that a
  dependency between packages is removed, or that packages are decoupled.
  The title must name packages or imports. Left out by title: changes of
  `go.mod` only (a library dropped or upgraded), and detectors of imports.
- **C.** Merged pull requests whose title speaks of documentation.

Both: at most three from one repository, at least 20 Go files before and
after. In A the pull request must change Go files outside tests. In C it must
change no Go file outside tests; one that does is counted and reported apart,
because Rust showed that titles let such pull requests in. None is left out
after its score is seen.

## What counts as success

1. C: the score does not move by more than 25 points, the margin of
   `compare`, in any, and stays the same in at least nine of ten.
2. A: the score rises at least twice as often as it falls, and it moves in at
   least half.
3. A: fan-out or coupling improves in at least half.

The first must hold for Go to be called supported. The second and third are
weaker than what was asked of Rust, and on purpose: a title about a
dependency says less than a title about a cycle, and removing one import of a
large package can move a whole graph or nothing. If they fail, the cases are
read one by one before anything is decided, and the README says what was
found.

For comparison, Rust: the score rose in 76 of 92 and fell in 6.
