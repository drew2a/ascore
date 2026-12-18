# Results: what does the score see in Go?

Conditions: `protocol.md`, written before the measurement. Parts 2 and 3 only; the comparison of the edges with
`go list` (part 1) is in `edges/results.md`.

Measured with `ascore` built from commit `aacf9d2b34f9885ff49b1d34f05875bc0829ecd2` (score version 9). This is the fifth run.
Lists: `listA.tsv` (117 pull requests), `listC.tsv` (45). How they were found: `queries.md`.
To measure again, from the repository root:

```sh
python3 notes/calibration/go/measure.py PATH/TO/ascore SCRATCH_DIR notes/calibration/go/listA.tsv notes/calibration/go/listC.tsv
python3 notes/calibration/go/analyze.py
```

It needs `gh` logged in and takes about 13 minutes. `SCRATCH_DIR` must exist.

## The three conditions

| Condition | Needed | Got | |
| --- | --- | --- | --- |
| C, largest move of the score | at most 25 points | 0 points | met |
| C, score stays the same | at least 9 of 10 | 42 of 42 | met |
| A, score rises against falls | at least 2 to 1 | 51 to 17 | met |
| A, score moves | at least half | 68 of 86, 79 % | met |
| A, fan-out or coupling improves | at least half | 65 of 86, 76 % | met |

All conditions are met. The first, the one that decides whether Go is supported, holds without any margin
needed: no pull request of C moved the score at all.

## The second, third, fourth and fifth runs

The second run used the commit `3b70bdb50603e89ba0e16a04f936d7300436785f`, after the change told below. It gave 51 to 17
in A, 68 of 85 moved, 64 of 85 with better fan-out or coupling, and 42 of 42 unmoved in C. Its files are not
kept; the commit before this one holds them.

Then a review found three mistakes in the reader: a variable of an interface type counted as an abstract export, a
file with no package clause could stand for its package, and a nested module used the root path inferred for a
tree without modules. The third run is the reader after those fixes. Two pull requests of A changed their
number, cockroachdb/cockroach 76354 by one point and ngocan-dev/mangahub_ 48 by 48, and nsgo-dev/nsgo-game 4006,
which could not be fetched in the second run, was measured again (+8, as in the first).

The comparison with `go list` then changed one rule: when two package names tie in a directory, the name of the
directory wins. The fourth run is the reader after that. Two pull requests of cockroachdb/cockroach changed by
one point each, and no count in the tables changed.

A review of the pull request then found six more mistakes (they are listed in `edges/results.md`); the one that
changes what is scanned is that names starting with `_` are now left out, as the Go tool leaves them out. The
fifth run is the reader after those. Two pull requests changed by one point: kubernetes/kubernetes 82255 went
from +1 to 0, so the score now rises in 51 and not 52, and nsgo-dev/nsgo-game 4006 from +8 to +9.

## The first run

The first run used the commit `179f614416340b42b916eeb01bb0f6c8081cb392`. Its files are kept beside these as
`reports-first-run.jsonl`, `results-first-run.csv` and `skipped-first-run.tsv`. Its table of conditions:

| Condition | Needed | Got | |
| --- | --- | --- | --- |
| C, largest move of the score | at most 25 points | 0 points | met |
| C, score stays the same | at least 9 of 10 | 39 of 39 | met |
| A, score rises against falls | at least 2 to 1 | 44 to 15 | met |
| A, score moves | at least half | 59 of 73, 81 % | met |
| A, fan-out or coupling improves | at least half | 56 of 86, 65 % | met |

Sixteen trees had no score then, because the reader found no internal edge in them. Twelve had no edge at all.
Between the runs the reader changed in two ways. It reads `vendor.mod` as a `go.mod` (moby and docker/cli keep
their module there), and a tree with no module at its root gets the path of its root from its imports (code from
before Go modules names its packages by a full path such as `github.com/containerd/containerd/images`, while the
tree starts at `containerd`). Neither the lists, the protocol nor the thresholds changed. The pull requests
of A and of C are the same ones, so the runs compare directly.

Result of the change: the sixteen trees now have a score, all conditions still hold, and the share of pull requests of A
where fan-out or coupling improves rose from 65 % to 75 %.

## Set A

117 chosen by title, 86 measured from 77 repositories, 31 skipped:

- 17: most changed files are not Go sources outside tests (the rule is carried over from the Rust measurement).
- 13: fewer than 20 Go files before or after.
- 1: the commit could not be fetched (coreos/go-etcd).

All 86 got a score. The changes of score are over all of them.

- Score: up 51, same 18, down 17. Median +2, mean +41, range -109 to +999.
- Acyclicity: up 8, same 78, down 0.
- Coupling: up 53, same 12, down 21. Fan-out: up 39, same 18, down 29.
- Modularity: up 40, same 19, down 27. Main sequence: up 41, same 7, down 38.

Acyclicity rose in 8, though the Go compiler refuses a cycle between packages. One was read: LumeWeb/portal 614,
"fix import cycle". Before it, `cmd` imported `cmd/internal/cli` and that package imported `cmd` back, with no
build constraint between them, so the branch did not build and the pull request repaired it. ascore saw a real
cycle. The other seven were not read; some of those repositories hold TypeScript or Python beside Go.

The median is small. Most pull requests remove one import in a large graph. The mean is pulled up by a few large moves.

### The 17 pull requests where the score fell

The first 15 fell in the first run too, with the same change. The last two are the trees that had no score then.

- Beaujr/emprometheus 80 (-60): moved shared types into a new `internal/types` package, 286 lines, and rewired seven packages to it.
- aleburrascano/altune 2040 (-18): added a shared file and two bridge files in `internal/shared` and `internal/app` to cut a cycle between catalog and discovery.
- aquasecurity/trivy 6652 (-109): moved artifact types under the `artifact` package and changed the imports in many files.
- availproject/op-evm 33 (-25): moved `Verifier` from `pkg/block` to `block`; three files changed, in a graph of 37 files.
- berachain/beacon-kit 2831 (-3): renamed `chain_ids.go`, added helpers to `chain` and pointed the three spec files at them.
- cilium/cilium 24337 (-2): moved the datapath cell into a new `pkg/datapath/cells.go` and changed imports in `daemon/cmd`.
- cockroachdb/cockroach 76354 (-4): extracted new packages out of `tree`, which changed imports in `sqlsmith`, `colexec` and the Bazel files.
- e2b-dev/runtime 2796 (-4): moved tests into package `nbd` and renamed two helper files there.
- erigontech/erigon 7206 (-15): moved the genesis structures out of `core`; the files listed are almost all import changes.
- falcosecurity/plugins 204 (-15): added a `common` package with constants and used it from `distribution`, in a graph of 46 files.
- getlantern/radiance 132 (-96): moved the socket path into `common/init.go`; four files changed, in a graph of 51 files.
- getporter/porter 930 (-1): moved the package-list code from `mixin` and `plugins` into `pkgmgmt`.
- hashicorp/boundary 1346 (-2): one file changed, `internal/observability/event/id.go`, which no longer imports `internal/db`.
- pingcap/tidb 22538 (-1): moved the security settings of `config` into the new package `store/tikv/config`.
- projectluojia/AI-Luo-Man-ga 45 (-7): CI files, documents, the Makefile and Go code moved away from `Core`; the title is a large refactor.
- kubernetes/kube-openapi 90 (-45): copied the `sets` helpers of apimachinery into a new `pkg/util/sets` and pointed `names_match.go` at it, in a graph of 24 files.
- threshold-network/keep-core 171 (-40): moved the chain interface and the relay configuration into new files of `pkg/beacon/relay`, and changed imports in `beacon`, `chain`, `ethereum` and `local`, in a graph of 53 files.

The pattern, offered as a reading and not tested: most of these pull requests create a new package or move a file, and the new node brings edges of its own. In small graphs (op-evm, falco plugins, radiance) one moved file is enough for 15 to 96 points. These lines say only what each pull request did; the edges of none were compared with `go list`. The file lists were read with `gh api`.

## Set C

45 chosen by title, 42 measured from 42 repositories, 3 skipped (2 with fewer than 20 Go files, 1 whose commit could not be fetched).
All 42 got a score; in the first run three (goreleaser, nomad, rancher/os) did not. The score did not move in any.

8 pull requests of C change a Go file outside tests (the title says documentation, the diff also touches code or doc comments).
They are measured and flagged in the column `changes_code` of `results.csv`.

| C | Measured | Scored | Score moved |
| --- | --- | --- | --- |
| all | 42 | 42 | 0 |
| without the flagged | 34 | 34 | 0 |
| only the flagged | 8 | 8 | 0 |

No pull request of C moved the score, so there is no line to write for any.

## What the score could not see, and what it can now

In the first run sixteen trees (13 of A, 3 of C; two are juju) got no score, twelve of them with no edge at all. The
cause was the reader and not the code: the commits are from before Go modules (2014 to 2018, and so no `go.mod`), or
keep their module in `vendor.mod` (moby and docker/cli in 2025). Checked on containerd at the parent of pull request 1956
and moby at that of 50337: neither has a `go.mod` at the root; containerd imports its own packages as
`github.com/containerd/containerd/images`, and moby has a `vendor.mod` whose `module` line is `github.com/docker/docker`.

After the change all sixteen have a score. Those that also moved:

| Tree | Score now | Change of the score |
| --- | --- | --- |
| containerd 1956 | yes | +3 |
| docker/cli 6239 | yes | 0 |
| moby 50337 | yes | 0 |
| fluxcd/flux 1027 | yes | +30 |
| goat-project/goat-one 8 | yes | +83 |
| juju 1103 | yes | +6 |
| juju 1202 | yes | +26 |
| kubernetes/kube-openapi 90 | yes | -45 |
| kubernetes/kubernetes 34759 | yes | +4 |
| openshift/origin 17335 | yes | +29 |
| m-lab/etl 869 | yes | +5 |
| keep-core 171 | yes | -40 |
| Azure/azure-sdk-for-go 16813 | yes | 0 |
| goreleaser 650 (C) | yes | 0 |
| nomad 2204 (C) | yes | 0 |
| rancher/os 2033 (C) | yes | 0 |

None is left without a score. Whether the edges now found are the right ones was not compared with `go list`.

## What was not done

- The inferred path of a tree without a module was not compared with the real one, except for containerd and moby, whose files were read.
- The first rule for A, "most changed files are Go sources", counts test files in the denominator but not in the numerator, as in the
  Rust measurement. It removed 17 pull requests that change many tests. It was not changed after the numbers were seen.
