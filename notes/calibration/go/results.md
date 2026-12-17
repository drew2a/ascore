# Results: what does the score see in Go?

Conditions: `protocol.md`, written before the measurement. Parts 2 and 3 only; the comparison of the edges with
`go list` (part 1) is not in this file.

Measured with `ascore` built from commit `dc479a577026c35125d946fd87020c8e7876fb85` (score version 7).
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
| C, score stays the same | at least 9 of 10 | 39 of 39 | met |
| A, score rises against falls | at least 2 to 1 | 44 to 15 | met |
| A, score moves | at least half | 59 of 73, 81 % | met |
| A, fan-out or coupling improves | at least half | 56 of 86, 65 % | met |

All conditions are met. The first, the one that decides whether Go is supported, holds without any margin
needed: no pull request of C moved the score at all.

## Set A

117 chosen by title, 86 measured from 77 repositories, 31 skipped:

- 17: most changed files are not Go sources outside tests (the rule is carried over from the Rust measurement).
- 13: fewer than 20 Go files before or after.
- 1: the commit could not be fetched (coreos/go-etcd).

Of the 86, 13 got no score, because ascore found almost no edges in them (see "What the score cannot see"). The
changes of score are over the other 73.

- Score: up 44, same 14, down 15. Median +2, mean +47, range -109 to +951.
- Acyclicity: up 8, same 69, down 0.
- Coupling: up 45, same 13, down 19. Fan-out: up 34, same 16, down 27.
- Modularity: up 36, same 18, down 22. Main sequence: up 36, same 8, down 32.

The median is small. Most pull requests remove one import in a large graph. The mean is pulled up by a few large moves.

### The 15 pull requests where the score fell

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

The pattern, offered as a reading and not tested: most of these pull requests create a new package or move a file, and the new node brings edges of its own. In small graphs (op-evm, falco plugins, radiance) one moved file is enough for 15 to 96 points. These lines say only what each pull request did; the edges of none were compared with `go list`. The file lists were read with `gh api`.

## Set C

45 chosen by title, 42 measured from 42 repositories, 3 skipped (2 with fewer than 20 Go files, 1 whose commit could not be fetched).
3 of the 42 got no score (goreleaser, nomad, rancher/os), for the same reason as in A. Over the other 39 the
score did not move in any.

8 pull requests of C change a Go file outside tests (the title says documentation, the diff also touches code or doc comments).
They are measured and flagged in the column `changes_code` of `results.csv`.

| C | Measured | Scored | Score moved |
| --- | --- | --- | --- |
| all | 42 | 39 | 0 |
| without the flagged | 34 | 31 | 0 |
| only the flagged | 8 | 8 | 0 |

No pull request of C moved the score, so there is no line to write for any.

## What the score cannot see

Sixteen trees (13 of A, 3 of C; two are juju) got no score. In twelve of them ascore found no edge at all:
containerd, docker/cli, moby, kubernetes/kube-openapi, openshift/origin, juju, fluxcd/flux, goat-one, goreleaser, nomad and
rancher/os at the commit measured. They are probably trees from before Go modules, or without a `go.mod` at the root; this was not checked. ascore
resolves imports through `go.mod`, so it finds no internal edge there. This is a limit of the reader, to be written in the
documentation of Go. It was not fixed here and none of these were left out after being seen. Others (azure-sdk-for-go, kubernetes/kubernetes, m-lab/etl, keep-core)
had a graph of a few hundred files in a tree of thousands, with too little connected to score.

## What was not done

- The reason for "no score" in the 16 trees was read from `counts` of `reports.jsonl`, not from the code of ascore.
- The first rule for A, "most changed files are Go sources", counts test files in the denominator but not in the numerator, as in the
  Rust measurement. It removed 17 pull requests that change many tests. It was not changed after the numbers were seen.
