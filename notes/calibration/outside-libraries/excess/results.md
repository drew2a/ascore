# Results: one number for the outside libraries nobody asked for

To measure again, from the repository root:

```sh
git clone https://gitlab.com/gitlab-org/api/client-go.git CLIENT_GO
git clone https://gitlab.com/gitlab-org/cli.git CLI
cd notes/calibration/outside-libraries/excess
python3 properties.py
python3 measure.py SCRATCH_DIR CLIENT_GO CLI ../results.csv listA2.tsv listB2.tsv listC2.tsv listS.tsv
```

`SCRATCH_DIR` must exist, and the three paths must be absolute. It needs `gh` logged in and takes about half an hour.
It writes `results.csv` and `skipped.tsv` here. One tree: `python3 excess.py DIRECTORY`.

Hypothesis and conditions: `../protocol-excess.md`. Lists, and how the protocol was read where it is silent:
`queries.md`. Both were written before the new sets were measured. Measured on 30 December 2026. No formula was changed
and no candidate was added.

**No candidate kept the six properties. By the protocol all four are out.** M4 came closest: it breaks property 6 only.
On the new and old data M4 then fails two of the six conditions, the second and the fourth.

## The six properties

| Property | M1 | M2 | M3 | M4 |
| --- | --- | --- | --- | --- |
| 1. A library that leaves never hurts | breaks | breaks | breaks | holds |
| 2. A library that comes never helps | breaks | breaks | breaks | holds |
| 3. A split helps | holds | holds | holds | holds |
| 4. A split that frees nobody does not help | holds | holds | holds | holds |
| 5. A new program does not help | holds | holds | breaks | holds |
| 6. It is stable | breaks | breaks | breaks | breaks |

The smallest counterexamples, all in `properties.py`:

- **1, M1 to M3.** Packages `a` and `b` need library `c`, and `a` needs `h` too. Remove `c`. M1 and M2 fall from 0.75 to
  0.50, M3 from 0.50 to 0.29. Nobody's excess has changed. For M4 the property is proved: a library that leaves takes
  one from `carried(p)`, or one from both `carried(p)` and `needed(p)`, or nothing.
- **2, M1 to M3.** `a` and `b` import `base`. `base` gets a new library. M1 and M2 rise from 0.33 to 0.56, M3 from 0.18
  to 0.33. A library that everybody needs improves all three.
- **5, M3.** A new program with its own library, in its own module, makes `L` larger. M3 rises from 0.29 to 0.42.
- **6, all four.** 300 packages all need one library. One of them gets a second library. M1 and M2 fall from 1.00 to
  0.50, M3 to 0.29, M4 to 0.50.

Two reservations about property 3:

- **The best split has no value.** `a` needs nothing, `b` is a `package main` with library `h`. Give `b` its own module.
  Now no public package carries a library, and by the protocol the tree is not measured. M4 goes from 0.50 to nothing.
  The same happens in property 1 when the last library leaves.
- **Packages from two modules.** If the packages that need the library sit in two modules and go together to a third,
  one of them may bring a heavy module along. In `properties.py` M1, M3 and M4 fall then, M4 from 0.67 to 0.31. This is
  a merge as well as a split, so it was not counted as a break.

### Property 6 cannot be had by a function of the mean excess

One added import can take a library to every package of a module. It can also be an import of another module of the
tree, and bring all that this module carries, `k` libraries at once. Let `x = f(m)`, where `m` is the mean excess and
`f` falls. In a large tree one import can move `m` from 0 to almost `k`, for any `k`. Property 6 then asks for `f(0) − f(k) ≤ 0.01` for every `k`.
So `f` would have the range 0.01 and would say nothing. The import that joins a light module to a heavy one is the very
thing that a split removes. A number that rewards the split has to jump when one import undoes it.

For M4 one more library for everybody moves `x` by `1 / ((1 + m)(2 + m))`. That is below 0.01 only when `m` is above 8.5,
that is when `x` is below about 0.105. So M4 is stable only where it is already bad. Of the 46 repositories of C, C2
and S with one module and a value, one new library in one package would move 7 by more than 0.01, and gookit/goutil
with its 49 public packages by 0.06. It also happened: gmlewis/go-fonts 18 took `golang.org/x/exp` out of one program,
and 267 public packages went from 0.50 to 1.00.

## The six conditions

No candidate kept all six properties, so none had a right to this table. It is given for M4, the best of them.

| Condition | Needed | Got | |
| --- | --- | --- | --- |
| 1. C2, stays the same | at least 9 of 10 | 54 of 54 | met |
| 1. C2, largest move | at most 0.01 | 0 | met |
| 2. A2, rises | at least half | 54 of 91, 59 % | met |
| 2. A2, falls | at most 1 of 10 | 11 of 91, 12 % | **not met** |
| 3. B2, rises against falls | at least 2 to 1 | 40 to 1 | met |
| 3. B2, falls | at most 1 of 10 | 1 of 55, 2 % | met |
| 4. D, rises in `a0dfb23a` | yes | 0.133 to 0.333 | met |
| 4. D, stays in the others | 74 of 74 | 74 of 74 | met |
| 4. The 12 falls of A where no module lost a library, stays | at least 9 | 4 of 12 | **not met** |
| 5. S, moves without a change of an import, a `go.mod` or a place | 0 | 0 of 2 | met |
| 6. C2 and S, trees measured | at least half | 708 of 712, 99 % | met |

The other three, for comparison. They are out by the properties too.

| Condition | M1 | M2 | M3 |
| --- | --- | --- | --- |
| 1. C2, stays | 54 of 54 | 54 of 54 | 54 of 54 |
| 2. A2, rises and falls, of 91 | 51 and 11, not met | 51 and 11, not met | 59 and 7, met |
| 3. B2, rises and falls, of 55 | 21 and 20, not met | 21 and 19, not met | 27 and 14, not met |
| 4. `a0dfb23a` rises, 74 others stay | met | met | met |
| 4. The 12 falls, stays | 6, not met | 4, not met | 4, not met |
| 5. S, moves | 1, met | 1, met | 1, met |

## The sets

| Set | Chosen | Compared | M4 before and after | Rose | Fell | Stayed | Trees not measured |
| --- | --- | --- | --- | --- | --- | --- | --- |
| A | 60 | 48 | 48 | 37 | 1 | 10 | 0 of 96 |
| B | 60 | 35 | 34 | 25 | 0 | 9 | 1 of 70 |
| C | 45 | 40 | 36 | 0 | 0 | 36 | 8 of 80, 10 % |
| D | 75 | 75 | 75 | 1 | 0 | 74 | 0 of 150 |
| A2 | 129 | 100 | 91 | 54 | 11 | 26 | 12 of 200, 6 % |
| B2 | 110 | 63 | 55 | 40 | 1 | 14 | 15 of 126, 12 % |
| C2 | 60 | 56 | 54 | 0 | 0 | 54 | 4 of 112, 4 % |
| S | 300 | 300 | 300 | 2 | 0 | 298 | 0 of 600 |

In C2 and S the sets differ in weight: S gives 600 trees from ten repositories. C2 alone is measured in 108 of 112.
Every new set has more than the 40 that were aimed at. `skipped.tsv` has the reasons for the rest, mostly fewer than 20 Go files.

## The cases that go against the expectation

### Falls in A2, 11

A new Go module was made in the tree in six:

- **danmestas/EdgeSync 23**, 0.214 to 0.145. Three SQLite drivers went to modules of their own, and the core stopped
  importing them. 17 public packages now need fewer libraries, the sum of needed fell from 101 to 37. Some
  other package of each module still imports a driver, so the packages carry what they carried. To need less counts as excess.
- **q15co/q15 10**, 1.00 to 0.80. A proxy moved out of the agent. The one public package that imported it needs 10
  libraries and not 11, and its module still carries 11. The same effect.
- **GizClaw/flowcraft 785**, 0.083 to 0.081. Implementations moved out of `core` to `agent`, `inference` and `sandbox`.
  No package that stayed carries more. The 18 new public packages carry 18 or 19 libraries each.
- **SamHennessy/hlive 31**, 0.156 to 0.139. The documentation site came in from another repository as a module, with
  seven packages that can be imported by name and that nobody would import.
- **googleapis/google-cloud-go 4635**, 0.133 to 0.131. Ten products got modules of their own. Each new module got one
  new package at its root that needs nothing and carries 10. No old package carries less.
- **ivpn/desktop-app 485**, 0.125 to 0.114. A client got its own module. The same pull request added a feature with
  `golang.org/x/crypto`, and the daemon carries one library more.

No Go module was made in the tree in five:

- **bnema/vev 189**, 0.50 to 0.33. The code moved to another repository and became an outside library that hidden
  packages need. The public packages that stayed carry it.
- **invopop/gobl 883**, 0.417 to 0.416. An addon moved to another repository. It had less excess than the mean.
- **oiweiwei/go-msrpc 114**, 0.234 to 0.234, a fall of 0.0008. Two packages moved to other repositories and came back as
  two libraries. One other library left.
- **datachainlab/cross 39**, 0.136 to 0.106. "Modules" are those of the Cosmos SDK, not of Go. The packages were cut
  into smaller ones, 24 public became 42, and the small ones need less of what they carry.
- **project-zot/zot 1789**, 0.02002 to 0.02000. "Module" means a package. A public package of test helpers was added.

The condition counts all of them, because the choice was by title. Of the 80 pull requests after which the tree has
more modules, M4 rose in 53 and fell in 6, 7.5 %. This was counted after the result was seen and is no reason to call the
condition met. In datachainlab/cross and EdgeSync the fall is wrong whatever the title says.

### A2, no value before or after, 9

- **otfabric/go-otfp 7**, **t3hk0d3/go-loqed 20**, **mickamy/injector 9**: 0.50, 0.25 and 0.50 before, nothing after. The program or
  the examples moved out, and the library carries nothing any more. A split cannot do better,
  and the number has nothing to say of them.
- **thebtf/mcp-mux 35**, **PetalBook-Server 187**, **franz101/sqd-go 30**: nothing before, 0.31, 0.16 and 0.20 after. Before,
  the tree had no package that others can import, and now it has. It gets a low number where it had none.
- **datex2-rtti-profiles 20**, **KubeGPU 18**, **rehost 23**: no value on both sides, because there is no library to carry
  or no public package.

### A2, stayed, 26

- Tools, tests or benchmarks that `excess.py` does not count, or that bring only new code: azure-service-operator 5740,
  operations-center 1433, godjango 41, ranger-ims-go 901, pebble 3818, goqu 461, gateway 6824, exasol-personal 443,
  gendi 88, beyla 2835, grpc-gateway 7718, leapmux 596, logur 62, herd 169.
- Programs or examples whose libraries the public packages carry anyway: axisml 78, origo 86, GoSite 19.
- A package was made or the module path was changed, no Go module: sdk-go 4, bitswan-automation-server 160, kegryn 150,
  oxia-client-go 1.
- The moved package needs what it carries, or the packages carry the same in their new modules: gocql-driver 1567,
  loglayer-go 11, quarc 35, coding-standards 265, vipengele/go 552.

### B2, 1 fall, 1 without a value, 14 stayed

- **nutanix-cloud-native/cluster-api-provider-nutanix 267**, 0.128 to 0.125. `klog` left the code and `zap` came for one
  program. The packages that logged with `klog` need less, and all of them now carry `zap`. The module lost two library
  names and gained one, and the number fell.
- **shapestone/shape-core 44**, 0.60 to nothing. The last outside library left. In the old set B the same happened to
  Pimmr/rig 14, from 1.00.
- No file that is counted changed its outside libraries, for example because only tests used the library: gqlgen 2866, aad-pod-identity 1205,
  check_system_basics 71, charon 2089, autobrr 1973, kubelogin 1112, dtls 635.
- Another library took its place, or other files still use it: okapi 162, micromdm 773, courier 658, gen 31.
- Every public package that carried the library also needed it: **cilium/ebpf 116**, kafmesh 29, collector-contrib 27835.
  `cilium/ebpf` went from two libraries to one, its users carry one less, and M4 stayed at 0.80.

### Old sets, the 12 falls of A where no module lost a library

M4 stayed in 4: libetcd 80, loomcycle 2076, ibc-go 4341, tanzu-framework 3343. It rose in 8.

- Rose, and rightly, 2: rancher/gitjob 326 and valon-technologies/gestalt 127. A public package moved to a module that
  carries less, 3 of 19 and 0 of 27. The condition is too strict here.
- Rose because new public packages with little excess joined the mean, 5: Flockdeck/flockdeck 577 (three, one of them
  at `cmd/uitests`), OdyseeTeam/odysee-api 364, orkestra-cc/orkestra 31 (six),
  redeyesecurity/iceberg-go 37, temporalio/temporal 3377. No old public package carries less.
- Rose because the root module was split up, 1: ubuntu/ubuntu-insights 144.

Even if the two rightful rises are taken out, M4 stays in 4 of 10.

In A there is one fall more: erigontech/erigon 2239, 0.0203 to 0.0200, the code went to another repository and the root
module imports two more libraries.

### S, 2 moves

- faiface/pixel `798c6c2a`, 0.160 to 0.182. A file stopped importing `go-gl/gl`, and the other three packages carry one less.
- confluentinc/confluent-kafka-go `d98c1432`, 0.0373 to 0.0376. An encryption package began to import `protobuf`, which the
  module carried already. Five packages need one library more, nobody carries less, and the number rose. Condition 5
  is met, because an import changed. The direction is wrong.

298 of the 300 commits moved nothing.

## What speaks against the measure

**1. The number charges users for libraries they do not get.** The protocol says that who imports one package of a module
gets the `require` list of the whole module. Since Go 1.17 that is not so in most ways. Four packages were imported from
an empty module with `go get` and `go mod tidy` (Go 1.26 and 1.27, 30 December 2026). The excess is what `excess.py` gives:

| Imported | Carried, by the measure | Needed, by the measure | Libraries in the user's `go.mod` besides the module |
| --- | --- | --- | --- |
| github.com/aquasecurity/trivy/pkg/uuid | 122 | 1 | 1 |
| google.golang.org/grpc/codes | 21 | 1 | 1 |
| github.com/zitadel/oidc/v3/pkg/crypto | 15 | 1 | 1 |
| github.com/pdfcpu/pdfcpu/pkg/log | 8 | 0 | 0 |

For `trivy/pkg/uuid` Go downloaded two modules, trivy and `google/uuid`. What the user does get is the version choice:
`go list -m all` shows 477 modules there, and they can raise the versions of his own. So the harm is real but it is not
the one that `carried` counts. In these four cases `needed` is what the user carries, and the excess is zero.

**2. It rewards needing more and punishes needing less.** `x` rises when the gap closes, and the gap closes from both sides.
An import between two packages of one module, for no reason, raises M4: with `a` and `b` that need one library each, from
0.50 to 0.67 when `a` imports `b`. In a tree of 300 packages one such import raised it from 0.09 to 1.00. In real trees:
the commit `d98c1432` of confluent-kafka-go rose for it, and EdgeSync 23, q15 10 and nutanix 267 fell for the opposite. In
EdgeSync the authors did what the measure should praise. ascore scores the import graph, where coupling is a cost.
A part that pays for coupling works against the other parts.

**3. It can be raised without anybody carrying less.** Add a public package that needs nothing, in a module of its own:
0.50 to 0.60. The protocol allows this. Rename a public package that carries too much to `internal`: 0.43 to 0.50. In A
M4 rose 37 times, and in 7 of these no public package that kept its place carries less. In A2 it was 11 of 54, although
some of those packages do carry less in their new place.

**4. It is mostly the number of libraries.** Over the 100 repositories of C, C2 and S that have a value, the rank
correlation of M4 with the number of outside libraries is −0.89. 74 are below 0.1 and 59 are below 0.05. A scale from 0 to
1 on which three of four well-known repositories stand in the lowest tenth tells little of them.

**5. An application gets a low number for no fault of its own.** aquasecurity/trivy has one module, 122 libraries and 522 packages
that could be imported, and gets 0.009. argoproj/argo-cd gets 0.012. They are programs. Nobody asked them to keep packages
in `internal`. charmbracelet/crush, a program with 71 libraries, keeps them there and is not measured. So a rename
decides between 0.01 and no value.

**6. `internal` and `package main` do not mark what users import.** Counted as public in the trees that were read: the end-to-end
tests of cluster-api-provider-nutanix (`test/e2e`, which needs all 15 libraries), `examples/data` of grpc-go, `example` of
zitadel/oidc, `soaktest` of confluent-kafka-go, the colour generator of the hlive documentation. In the other direction,
orkestra-cc/orkestra 31 has a module at `backend/internal/addons/aimodels` whose module path has no `internal` in it. By its
import path it is public, and six hidden packages became public by the split. The number rose by that alone.

**7. Not measured is rare, and it strikes in the wrong place.** Of the 1284 trees outside D, 40 have no value. But
among them are three splits of A2 after which the library carries nothing, and the two repositories that got rid of
their last library. If it is part of one score, a tree that reaches the goal loses that part. To give 1 there would be a change of the protocol, and it was not made here.

**8. A library that all need is invisible.** cilium/ebpf 116 and most removals of a widely used library leave M4 as it is.
That follows from the definition. A reader who sees "a number for the outside libraries" would not expect it.

## Verdict

The hypothesis falls. No candidate has the six properties, and property 6 cannot be had together with the purpose of the
measure. If property 6 is dropped, M4 still fails conditions 2 and 4. Objections 1 and 2 do not go away with another formula
over `needed` and `carried`, because they are about these two sets.
