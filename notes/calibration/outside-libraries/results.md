# Results: does the footprint see a module split?

To measure again, from the repository root:

```sh
git clone https://gitlab.com/gitlab-org/api/client-go.git CLIENT_GO
git clone https://gitlab.com/gitlab-org/cli.git CLI
cd notes/calibration/outside-libraries
python3 measure.py SCRATCH_DIR CLIENT_GO CLI listA.tsv listB.tsv ../go/listC.tsv
```

`SCRATCH_DIR` must exist, and the three paths must be absolute. It needs `gh` logged in and takes about 9 minutes.
It writes `results.csv` and `skipped.tsv` here, and the libraries of every module to `SCRATCH_DIR/reports.jsonl`.
Set D is every commit by the author in the two clones, so later commits by him would join it.

Conditions: `protocol.md`, written before the measurement. Lists: `queries.md`. Measured on 30 December 2026.
`footprint.py` was not changed after the first pull request was measured.

## The four conditions

| Condition | Needed | Got | |
| --- | --- | --- | --- |
| 1. C, footprint stays the same | at least 9 of 10 | 40 of 40 | met |
| 2. A, footprint falls | at least 2 of 3 | 42 of 48, 88 % | met |
| 2. A, footprint rises | at most 1 of 10 | 1 of 48, 2 % | met |
| 3. B, footprint falls | at least half | 25 of 35, 71 % | met |
| 3. B, falls against rises | at least 2 to 1 | 25 to 0 | met |
| 4. D, falls in `a0dfb23a` | yes | 12.00 to 6.02 | met |
| 4. D, moves in the others | at most 3 of 74 | 0 of 74 | met |

## The sets

| Set | Chosen | Measured | Skipped | Rose | Fell | Stayed | Median change | Range |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| A | 60 | 48 | 12 | 1 | 42 | 5 | -1.76 | -19.24 to +2.00 |
| B | 60 | 35 | 25 | 0 | 25 | 10 | -1.00 | -2.00 to 0 |
| C | 45 | 40 | 5 | 0 | 0 | 40 | 0 | 0 to 0 |
| D | 75 | 75 | 0 | 0 | 1 | 74 | 0 | -5.98 to 0 |

Why pull requests were skipped:

- A: 11 have fewer than 20 Go files, 1 has no `go.mod` before or after.
- B: 19 have fewer than 20 Go files, 4 have no `go.mod` before or after, 2 change `go.mod` and no Go file.
- C: 1 has fewer than 20 Go files, 3 have no `go.mod` before or after, 1 commit could not be fetched (moby/moby 17722).

The protocol does not say what to do with a tree where no Go file belongs to a module. The mean is over no files, so
there is no footprint. The rule to skip such a tree was written into `measure.py` before A, B and C were measured.
Counting the 3 of C as unchanged would only help the condition.

In A, 31 of the 60 titles name the dependencies as the reason or name the library that is kept apart. Of these,
23 were measured: 21 fell, 2 stayed. The other 29 titles say only that a module is split. Of these, 25 were
measured: 21 fell, 3 stayed, 1 rose.

## Trees with more than one module

| Set | Pull requests | More than one module before | After |
| --- | --- | --- | --- |
| A | 48 | 20 | 46 |
| B | 35 | 12 | 12 |
| C | 40 | 24 | 24 |
| All | 123 | 56, 46 % | 82, 67 % |

That is 138 of 246 trees. A was chosen for its splits, so the number after says little there. C was not chosen for
modules, and 24 of its 40 repositories have more than one. They are repositories with at least 1000 stars. A
`go.mod` counts here even when its directory holds only test files or no Go files.

## The cases that go against the expectation

One in all four sets: one rise in A, no rise in B, no move in C, no move in D other than `a0dfb23a`.

- erigontech/erigon 2239, 62.00 to 64.00. It moved `secp256k1` to another repository, not to a module of the same
  tree, and began to use `erigon-lib`, which is in another repository too. The root module imports two more
  libraries, and the tree still has one module.

## The ones that did not move

These do not go against a condition, but they show what the measure cannot see.

Set A, 5:

- contract-to-cash/core 139, dcarrillo/whatismyip 56, tinygo-org/tinygo 5039: only test files moved to the new
  module. The root `go.mod` lost many lines, and the measure leaves test files out.
- fullofcaffeine/beadshx-public 163: the new module is for generated code that is not in the repository.
- iotaledger/iota.go 424: the split was made in another repository. Here one library name replaced another.

Set B, 10:

- fortio/fortio 582, kolesa-team/go-webp 44: `testify` was imported by test files only.
- telepresenceio/telepresence 2320: `k8s.io/kubernetes` was imported by a test only, and moved under `testdata`.
- hyperledger/fabric-lib-go 52 and 54, rudderlabs/analytics-go 40: another library took the place of the removed one.
- container-registry/harbor-satellite 83, danielxxomg/bak-cli 12, kgateway-dev/kgateway 10722: the library left some
  files, and other files of the module still import it.
- arwoosa/vulpes 1: the removed package was the project's own `errors`, not a library.

## What the falls in A are made of

The conditions are met, but a fall does not always mean that somebody carries fewer libraries.

- In 12 of the 42 falls no module that existed before lost a library. In one of them, ubuntu/ubuntu-insights 144, the
  root module was split up and is gone. In the other 11 the footprint fell because files now live in a new module
  with fewer libraries. In cnuss/libetcd 80 seven example files got modules of their own, the root module still imports the
  same 11 libraries, and the footprint fell from 11.00 to 7.77. In OdyseeTeam/odysee-api 364 the tree gained a
  module with two libraries that no counted file imported before, and the footprint fell from 36.00 to 35.28.
- So the measure can improve when a small module with few libraries is added. The protocol rejected division by the
  number of libraries for a similar reason, and the mean over files does not remove the effect.
- The measure counts what the files of a module import. When a module imports another module of the same tree, the
  libraries of that other module are not added, although whoever builds the first one gets them.
