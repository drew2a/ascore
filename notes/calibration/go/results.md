# Results: what does the score see in Go?

Conditions: `protocol.md`, written before the measurement. Parts 2 and 3 only; the comparison of the edges with
`go list` (part 1) is in `edges/results.md`.

Measured with `ascore` built from commit `9fd1bad` (score version 9). This is the sixth run.
Lists: `listA.tsv` (117 pull requests), `listC.tsv` (45). How they were found: `queries.md`.
To measure again, from the repository root:

```sh
python3 notes/calibration/go/measure.py PATH/TO/ascore SCRATCH_DIR notes/calibration/go/listA.tsv notes/calibration/go/listC.tsv
python3 notes/calibration/go/analyze.py
```

It needs `gh` logged in and takes about 15 minutes. `SCRATCH_DIR` must exist.

## The three conditions

| Condition | Needed | Got | |
| --- | --- | --- | --- |
| C, largest move of the score | at most 25 points | 0 points | met |
| C, score stays the same | at least 9 of 10 | 42 of 42 | met |
| A, score rises against falls | at least 2 to 1 | 42 to 25 | not met |
| A, score moves | at least half | 67 of 84, 80 % | met |
| A, fan-out or coupling improves | at least half | 57 of 86, 66 % | met |

The condition that decides whether Go is supported holds: no pull request of C moved the score. The rise
against falls in A is 1.68 to 1 and does not reach 2 to 1. The protocol says that then the cases are read one by
one before anything is decided; nothing was changed to make the number pass. The reading is in "The falls, read
one by one" below.

## The sixth run

The sixth run used the commit `9fd1bad`. The node of the graph is now a Go package, shown as `dir/*.go`, and not a
file; an import makes one edge between two packages. Before, an import made an edge to every file of the package.

The run was made twice. In the first attempt the rule "at least 20 Go files" counted the nodes of the report, which
are now packages, and dropped 11 pull requests that had been measured before; the rule was meant to count files.
The numbers below are from the second attempt. The rule now counts Go files on disk (not tests, not under `vendor`
or `testdata`, not names that start with `_` or `.`), because the report counts packages. The same 86 pull requests
of A as in the fifth run were measured.

Set A: 117 chosen by title, 86 measured, 31 skipped (13 with fewer than 20 Go files, 17 whose changed files are
mostly not Go sources, 1 whose commit could not be fetched). Two measured ones have no score, hashicorp/nomad 18652
(640 JavaScript files and 171 Go packages) and ngocan-dev/mangahub_ 48. A report has no score when fewer than half
of its nodes take part in any import (`connected * 2 >= n` in `src/metrics.rs`), and that holds for both. The
changes below are over the 84 that have a score.

- Score: up 42, same 17, down 25. Median +0.5, mean +43, range -105 to +892.
- Acyclicity: up 10, same 76, down 0 (of 86). Coupling: up 50, same 16, down 20. Fan-out: up 18, same 47, down 21.
- Modularity: up 33, same 18, down 35. Main sequence: up 37, same 9, down 40.

Set C: 45 chosen by title, 43 measured, 2 skipped (1 with fewer than 20 Go files, 1 whose commit could not be
fetched, moby/moby 17722). 42 have a score (kubernetes-sigs/agent-sandbox 288 has none). The score did not move in
any of the 42. 8 of the 43 change a Go file outside tests; none moved either.

### Against the fifth run

Of the 84 pull requests of A with a score in both runs: 6 went from up to down, 2 from down to up, 8 became
the same (7 from up, 1 from down), and 8 that were the same now move (5 down, 3 up). The other 60 kept their
direction (37 up, 14 down, 9 same).

The five largest changes of the score delta, fifth run to sixth:

| Pull request | Delta, fifth run | Delta, sixth run |
| --- | --- | --- |
| LumeWeb/portal 614 | +364 | +892 |
| goat-project/goat-one 8 | +83 | +399 |
| tiagofur/kakoclaw 61 | +634 | +888 |
| scttfrdmn/globus-go-sdk 1 | +397 | +565 |
| massalabs/station 959 | +449 | +325 |

### Acyclicity in A

Acyclicity rose in 10 and fell in none. The Go compiler refuses a cycle between packages, so each needs a reason.
The five read below are all pull requests whose title says that they fix an import cycle. The parent commit did not
build, and ascore saw a real cycle between packages; the pull request removed it. Number of cycles before and after
is in `results.csv`.

| Pull request | Acyclicity before to after | Reason |
| --- | --- | --- |
| LumeWeb/portal 614 | 0.68 to 1.00 | `cmd` and `cmd/internal/cli` import each other (as in the fifth run) |
| scttfrdmn/globus-go-sdk 1 | 0.80 to 1.00 | `pkg/core` and `pkg/core/transport` import each other; the pull request adds `transport_init.go` |
| tiagofur/kakoclaw 61 | 0.70 to 1.00 | `pkg/tools` imports `pkg/channels`, which imports `pkg/agent`, which imports `pkg/tools` |
| massalabs/station 959 | 0.88 to 1.00 | title "refactor to fix import cycle"; one cycle of two nodes, removed by moving code across `int/` and `pkg/` |
| github/gh-aw 34584 | 0.89 to 0.93 | `pkg/logger` and `pkg/timeutil` import each other; two cycles became one |

The other five: ngocan-dev/mangahub_ 48 (title "Break import cycles", manga and history imported each other, 5
cycles before and none after, no score), and cockroachdb/cockroach 76354 and 79938, determined-ai/determined 8238
and iotaledger/wasp 688, where the number of cycles stays the same (58, 60, 210, 1) and acyclicity moves by less
than 0.001. These four were not read.

### The falls, read one by one

The 25 pull requests of A whose score fell in the sixth run, read with `reports.jsonl` (nodes, edges, directories
before and after) and with the title, body and file list from GitHub. Nothing was cloned or run. "Fifth" is the
delta of the fifth run. The sub-metrics are those that fell by more than 0.0005; "none" means that no one did and
the fall is rounding. Classes:

- n: noise, the score moves by 25 points or less, the margin `ascore compare` treats as no change.
- p: the fix adds a package, so the graph gets a node and edges.
- m: the fix moves code between existing packages, or removes one, and coupling or modularity gets worse though the named dependency is gone.
- o: the pull request does much else, so its title does not describe it. None found.
- x: a mistake of ascore. None found.

The seven falls larger than 25 points:

- aquasecurity/trivy 6652 (-105, fifth -109, class m): 46 files, +629 and -625 lines. The `ArtifactReference` type moved from `pkg/fanal/types` to `pkg/fanal/artifact`, and imports changed in 30 or more files. The number of packages stays at 484, edges go from 1828 to 1834. Coupling fell by 0.046 and modularity by 0.002: types that many packages used now sit in a package that those packages did not import before.
- Beaujr/emprometheus 80 (-62, fifth -60, class p): the optimization types moved out of `internal/emhass` into the new `internal/types`. Packages go from 15 to 16 and edges from 38 to 44; modularity, coupling and main sequence fell. In a graph of 15 nodes one new node with six edges is enough.
- falcosecurity/plugins 204 (-55, fifth -15, class p): two files changed, +31 lines. The new package `build/registry/pkg/common` holds constants that `distribution` uses. Packages 25 to 26, edges 19 to 20. In a graph this small one node moves modularity by 0.015 and main sequence by 0.020.
- threshold-network/keep-core 171 (-53, fifth -40, class p): the new packages `pkg/beacon/relay/chain` and `pkg/beacon/relay/config` took the chain interface and the relay configuration. Packages 38 to 40, edges 37 to 41. The title says "avoid import cycles"; there was none yet (the body says it may come as the code grows).
- kubernetes/kube-openapi 90 (-51, fifth -45, class p): a copy of the `sets` helper of apimachinery went into the new `pkg/util/sets` (+236 lines), and `names_match.go` imports it. Packages 13 to 14, edges 11 to 12. Modularity fell by 0.020.
- availproject/op-evm 33 (-34, fifth -25, class m): `Verifier` moved from `pkg/block` into the `block` package; the package that held it is gone. Packages go from 18 to 17 and edges from 15 to 13, and modularity fell by 0.017 in a graph of 18.
- getlantern/radiance 132 (-29, fifth -96, class m): the socket path moved into `common/init.go`, and `vpn/ipc` reads it from there. Packages stay at 16, edges 38 to 39; modularity and main sequence fell. The fifth run, with file nodes, saw -96 here.

The 18 falls of 25 points or less, all class n:

| Pull request | Delta | Fifth | Fell | One line |
| --- | --- | --- | --- | --- |
| juju/juju 1103 | -16 | +6 | modularity, coupling, fan-out, main sequence | breaks `state` from `apiserver/params`; edges 1066 to 1095 |
| m-lab/etl 869 | -15 | +5 | coupling | factory code reorganized; nodes and edges do not change |
| yaklabco/dot 39 | -8 | +34 | coupling | decouples the checks of `doctor`; edges 47 to 50 |
| pingcap/tidb 31134 | -7 | 0 | fan-out, main sequence | moves a variable into new `topsql/state`; packages 255 to 256 |
| erigontech/erigon 16986 | -6 | 0 | coupling, fan-out, main sequence | `datadir` no longer imports `kv`; edges 3375 to 3399 |
| cockroachdb/cockroach 76354 | -4 | -4 | fan-out, main sequence | extracts three packages out of `tree` |
| pingcap/tidb 22538 | -4 | -1 | coupling, main sequence | moves security settings into new `store/tikv/config` |
| e2b-dev/runtime 2796 | -3 | -4 | coupling, main sequence | tests moved into package `nbd`; one edge added |
| tinygo-org/drivers 812 | -3 | 0 | modularity, coupling | `ssd1xxx` no longer imports `machine`; edges 411 to 420 |
| FuturFusion/operations-center 1228 | -2 | +65 | modularity | `client` and `cli` no longer depend on `services`; four edges fewer |
| cilium/cilium 24337 | -2 | -2 | coupling, main sequence | datapath cell moved to `datapath/cell.go`; five edges added |
| erigontech/erigon 7206 | -2 | -15 | coupling, fan-out | genesis structures moved out of `core`; packages 271 to 273 |
| matrixorigin/matrixone 21040 | -2 | +2 | modularity | code moved to avoid a cycle; one package added |
| Azure/azure-sdk-for-go 16813 | -1 | 0 | none | removes imports of `azcore`; two edges fewer |
| aleburrascano/altune 2040 | -1 | -18 | fan-out | cuts the catalog and discovery cycle; nodes and edges do not change |
| berachain/beacon-kit 2831 | -1 | -3 | main sequence | cycle removed in the spec files; nodes and edges do not change |
| moby/moby 50337 | -1 | 0 | none | removes a dependency on the legacy `distribution` package; the graph is the same size |
| onflow/flow-go 8303 | -1 | +3 | none | resolves an import cycle in the runtime environment; one edge fewer |

Summary. Of the 25 falls, 18 are class n, 4 are class p (emprometheus, falco plugins, keep-core, kube-openapi),
3 are class m (trivy, op-evm, radiance), none is class o, none is class x. In every class p case the new package
adds a node, and in graphs of 13 to 38 packages one node is worth 50 or more points; in the large graphs the same
pattern moves the score by one to six points. Among the moves larger than 25 points in either direction, 17 are
rises and 7 are falls; the condition itself stays "not met" at 42 to 25.

## The fifth run

The table of conditions of the fifth run:

| Condition | Needed | Got | |
| --- | --- | --- | --- |
| C, largest move of the score | at most 25 points | 0 points | met |
| C, score stays the same | at least 9 of 10 | 42 of 42 | met |
| A, score rises against falls | at least 2 to 1 | 51 to 17 | met |
| A, score moves | at least half | 68 of 86, 79 % | met |
| A, fan-out or coupling improves | at least half | 65 of 86, 76 % | met |

The fifth run used the commit `aacf9d2b34f9885ff49b1d34f05875bc0829ecd2`. The sections "Set A" and "Set C" below are its numbers.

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

## Set A (fifth run)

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

## Set C (fifth run)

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
