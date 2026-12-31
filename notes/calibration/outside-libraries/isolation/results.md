# Results: how much of the code stands clear of outside libraries

To measure again, from the repository root:

```sh
git clone https://gitlab.com/gitlab-org/api/client-go.git CLIENT_GO
git clone https://gitlab.com/gitlab-org/cli.git CLI
cargo build --release
cd notes/calibration/outside-libraries/isolation
python3 properties.py
python3 measure.py SCRATCH OLD_SCRATCH CLIENT_GO CLI old
python3 measure.py SCRATCH OLD_SCRATCH CLIENT_GO CLI new
python3 conditions.py
```

The paths must be absolute and the two scratch directories must exist. OLD_SCRATCH may be empty, then the old pull requests are
fetched again. The commits of S, S2 and S3 need full clones in `SCRATCH/S/OWNER_NAME`. It needs `gh` logged in. One
tree: `python3 isolation.py DIRECTORY`.

Hypothesis and conditions: `../protocol-isolation.md`. Lists, and how the protocol was read where it is silent: `queries.md`.
Both were written before the new sets were measured. Measured on 30 December 2026. No candidate was changed or added.

**No candidate meets the six conditions, so the protocol selects none.** R and L meet conditions 5 and 6 and miss 1, 2, 3 and
4. P misses all six. Condition 1 hangs on a reading, and conditions 2 and 3 do not.

## The properties

All three proofs are right. In 2000 random trees none of the three broke, with any candidate. Each says less than it seems to.

1. **Monotone.** It holds while the code stays where it is, and in a real commit it does not stay. In
   set E, short-d/short 167 took `cobra` out of two packages and nobody needs more. The needs alone give +0.0019, 23 new lines give
   −0.0023, and R falls. For P the property is only "does not fall": a package that goes from six libraries to one does not move it.
2. **The cut does not matter.** It holds.
3. **New code pulls `x` towards its own value.** It holds for a new package. A new file in an old package has no value of
   its own. It takes that of the package. Clean code of 100 lines, put into a package with five libraries, lowers R from 0.583 to 0.444.

Outside github.com, gitlab.com and bitbucket.org the name of a library still comes from `go.mod`. A missing `require` line for `k8s.io/api` makes two
libraries of `k8s.io/api/core` and `k8s.io/api/apps`. Adding the line raises R from 0.667 to 0.750, and no source file changes.

### The wrong moves of the last run

A package has 100 lines if nothing else is said. "Five" needs five libraries, "clean" needs none. All moves are in `properties.py`.

| Move | R | L | P | Now |
| --- | --- | --- | --- | --- |
| Two fives are merged | same | same | same | gone |
| A five is cut in two | same | same | same | gone |
| Two packages with a library each are merged | falls | falls | same | gone |
| A `go.mod` is added, a package is renamed to `internal` | same | same | same | gone |
| Ten packages of one line are added beside a five | 0.167 to 0.242 | 0.279 to 0.344 | 0 to 0.091 | bounded by their share of the lines, property 2 |
| A constant of two lines is cut off from a five | 0.167 to 0.183 | 0.279 to 0.293 | 0 to 0.020 | bounded, property 2 |
| One library of a five moves behind a new package of ten lines | 0.167 to 0.197 | 0.279 to 0.299 | same | bounded, property 2 |
| A clean package beside a five is deleted | 0.583 to 0.167 | 0.639 to 0.279 | 0.500 to 0 | remains, accepted in property 3 |
| A program with five libraries is deleted beside a clean one | 0.583 to 1 | 0.639 to 1 | 0.500 to 1 | remains, accepted in property 3 |
| A library is copied into the tree | 0.500 to 1 | 0.500 to 1 | 0 to 1 | remains, accepted by name |
| Five libraries go behind one outside library | 0.167 to 0.500 | 0.279 to 0.500 | same | remains, accepted by name |
| A five moves to another repository, its user imports it from there | 0.167 to 0.500 | 0.279 to 0.500 | same | remains, the same thing |
| A library moves from a light package to a five | 0.333 to 0.571 | 0.389 to 0.631 | 0 to 0.500 | **remains, not accepted anywhere** |
| A library moves from a five to a clean package | 0.583 to 0.350 | 0.639 to 0.401 | 0.500 to 0 | **remains, not accepted anywhere** |

### New ones

| Move | R | L | P | What is wrong |
| --- | --- | --- | --- | --- |
| Eight packages import a library. Then one wrapper does, and they import the wrapper | same, 0.500 | same | same | the library is now used in one place, and that is the principle of the protocol |
| The wrapper is thrown away | same | same | same | the reverse |
| 100 lines of comment are written in a clean package | 0.583 to 0.722 | 0.639 to 0.760 | 0.500 to 0.667 | comments are paid |
| 100 lines of comment are written in a five | 0.583 to 0.444 | 0.639 to 0.519 | 0.500 to 0.333 | comments are punished |
| A five is rewritten in half the lines | 0.583 to 0.722 | 0.639 to 0.760 | 0.500 to 0.667 | it needs what it needed |
| A clean package is copied twice more | 0.583 to 0.792 | 0.639 to 0.820 | 0.500 to 0.750 | copied code is paid |
| One library is replaced by three repositories of one project | 0.750 to 0.625 | 0.750 to 0.667 | same | the name is still a poor unit |

The comments, the shorter code and the copy follow from property 3, but the protocol speaks there of code and not of
comments. The wrapper follows from the definition of `needed`.

## The old sets, a first look

| Set | Compared | R rose, fell | L | P |
| --- | --- | --- | --- | --- |
| A | 48 | 18, 3 | 18, 3 | 5, 12 |
| B | 35 | 27, 6 | 27, 6 | 16, 10 |
| C | 40 | 1, 1 | 1, 1 | 1, 1 |
| D | 75 | 11, 13 | 11, 13 | 4, 4 |
| A2 | 99 | 44, 18 | 44, 18 | 25, 30 |
| B2 | 61 | 49, 4 | 49, 4 | 26, 18 |
| C2 | 55 | 1, 2 | 1, 2 | 0, 3 |
| S | 300 | 51, 111 | 38, 124 | 28, 134 |
| A3 | 111 | 51, 20 | 50, 21 | 30, 35 |
| B3 | 87 | 54, 18 | 55, 17 | 34, 28 |
| C3 | 47 | 1, 4 | 1, 4 | 2, 3 |
| S2 | 271 | 57, 109 | 56, 110 | 34, 131 |

B3 alone would have missed condition 3: 18 of 87 fell with R, 21 %.

All six named cases go as the protocol asks, with all three candidates.

| Case | Asked | R | L | P |
| --- | --- | --- | --- | --- |
| EdgeSync 23 | rise | 0.320 to 0.499 | 0.414 to 0.538 | 0.206 to 0.235 |
| go-rapidsnark 15 | rise | 0.631 to 0.657 | 0.651 to 0.668 | 0.384 to 0.386 |
| datachainlab/cross 39 | rise | 0.104 to 0.125 | 0.233 to 0.247 | 0.0007 to 0.0013 |
| lefthook 813 | not fall | 0.1707 to 0.1726 | 0.2818 to 0.2831 | 0.0256 to 0.0264 |
| confluent-kafka-go `d98c1432` | fall | 0.527 to 0.522 | 0.582 to 0.578 | 0.384 to 0.381 |
| client-go `a0dfb23a` | stay | 0.154, same | 0.270, same | 0, same |

## The six conditions on the new sets

| Condition | R | L | P |
| --- | --- | --- | --- |
| 1. C4, 49 compared: `x` the same, 90 % asked | 41, 84 % | 41, 84 % | 41, 84 % |
| 1. largest move, 0.01 allowed | 0.0017 | 0.0018 | 0.0039 |
| 1. | **not met** | **not met** | **not met** |
| 2. E, 53 compared: rose, 50 % asked | 32, 60 % | 32, 60 % | 19, 36 % |
| 2. fell, 10 % allowed | 19, 36 % | 19, 36 % | 29, 55 % |
| 2. | **not met** | **not met** | **not met** |
| 3. B4, 56 compared: rose, 50 % asked | 39, 70 % | 40, 71 % | 24, 43 % |
| 3. fell, 10 % allowed | 14, 25 % | 13, 23 % | 21, 38 % |
| 3. | **not met** | **not met** | **not met** |
| 4. S3, 291 commits with the same needs: above 0.01 | 2 | 2 | 2 |
| 4. largest move | 0.025 | 0.025 | 0.049 |
| 4. | **not met** | **not met** | **not met** |
| 5. S3, 9 other commits: right, 90 % asked | 9 of 9 | 9 of 9 | 7 of 9 |
| 5. | met | met | **not met** |
| 6. `x` from 0.1 to 0.9, of 59, half asked | 44, 75 % | 57, 97 % | 13, 22 % |
| 6. between the quartiles, 0.15 asked | 0.239 | 0.179 | 0.082 |
| 6. rank correlation with the number of libraries | −0.72 | −0.72 | −0.37 |
| 6. with `coupling` | −0.03 | −0.03 | 0.15 |
| 6. | met | met | **not met** |

**What hangs on a reading.** Condition 1 is read strictly: a move of one comment line is a move. If moves up to 0.001 counted as
"the same", 48 of 49 would stay with R and the condition would be met. Six of the eight that moved change code as well. Conditions 2 and 3 fail either way. With that same allowance R
in E rises in 17 of 53 and falls in 10 (19 %), and in B4 rises in 26 of 56 and falls in 8 (14 %). Then both also miss the half that should rise.

**What condition 5 is worth.** It rests on nine commits, and five of them are from one repository, djylb/nps. Eight have a deserved direction.

## The sets

| Set | Chosen | Compared | Skipped | No value |
| --- | --- | --- | --- | --- |
| E | 76 | 53 | 17 | 6 |
| B4 | 84 | 56 | 26 | 2 |
| C4 | 55 | 49 | 2 | 4 |
| S3 | 300 | 300 | 0 | 0 |

A tree has no value when it has no `go.mod`. The reasons for the skipped are in `skipped.tsv`.

## The cases that go against the expectation

"Needs part" is what R would have moved had every package kept its lines.

### C4, moved, 8

All eight were chosen by title, and six of them change code beside the documentation.

- Comments: elazarl/goproxy 768 (−0.0017, 85 lines more, nearly all doc comments), tailscale/tailscale 11728 (four lines more).
- Code as well: apache/trafficcontrol 7038 (a check of a return code), hetznercloud/cli 1193 (a check of two flags),
  mmcloughlin/avo 252 (a generator for the README), ostafen/digler 19 (a printed licence line), kubescape/kubescape 7671 (a table loses
  30 lines), sw33tLie/bbscope 86 (a fix of paging). No package needs other libraries in any of them. All move R by 0.0002 or less.

### E, fell with R and L, 19

- **The wrapper itself brings needs, or a package begins to use what it was spared**
  - AndreZiviani/aws-fuzzy 43 (−0.021): the code of `granted` is taken over in part, and nine packages need eight libraries more.
  - keptn-contrib/dynatrace-service 457 (−0.013): the adapter for cloud events sits in a package that was clean and that nine others import.
  - mini-maxit/backend 180 (−0.033): `*gorm.DB` gives way to an interface of the project. The package of the interface also opens the database, so two packages of
    generated mocks need four libraries more.
  - chainguard-dev/terraform-provider-imagetest 38 (−0.010): the wrapper logs, and the logger of the project needs two libraries.
  - rusq/slackdump 493 (−0.005): `slack.Client` goes behind an interface, and the generated mock of it, 899 lines, needs 16 libraries.
  - Ethernal-Tech/blade-legacy 112 (−0.0002): 13 packages drop the import of `ethgo`. All still need it through the tree.
  - projectriff/cli 87 (−0.004): one package begins to import another one of the tree and needs its libraries.
- **The libraries are isolated as asked, and the number falls**
  - gork-labs/gork 2 (−0.184, the largest move): each of four routers gets an adapter package of its own. The core begins to need two
    libraries, and 4168 lines of a light generator leave.
  - dotvezz/mak-cache 15 (−0.0016): `caddy` moves to a plugin package. The needs part is +0.013. The new package pulls the mean down by more.
  - short-d/short 167 (−0.0003): `cobra` leaves two packages. New lines in them weigh more.
  - Statiko-dev/Statiko 12 (−0.0017): no need changes, 262 lines are added.
- **One library for another**
  - d0ugal/graith 1218 (−0.0016): two repositories of one project for one.
  - smartcontractkit/chainlink-stellar 118 (−0.0004): `dcrd` for `go-ethereum`, which seven of eight packages still need.
- **Only the number of lines changed**, all below 0.001: Tei1988/cderun 302, apache/iceberg-go 2635, kibou-tools/kibou 175,
  reaper47/recipya 141, writer/cerebro 160, zon/ralph 183.

E, stayed, 2: Hyperledger-TWGC/tape 158 (packages change their place), hugelgupf/p9 46 (one library for one).

With P 13 more fall: 24DSO-lab/kubron 22, VKCOM/statshouse 1754, anchore/grype 224, datarobot-oss/cli 460, emoss08/Trenova 781,
eschercloudai/unikorn 19, kai-scheduler/KAI-Scheduler 707, kubernetes-sigs/gcp-filestore-csi-driver 932, kubernetes/perf-tests 3275,
outscale/packer-plugin-outscale 246, rancher/steve 607, scroll-tech/scroll 186, zilliztech/milvus-backup 1439. In all of them no
package becomes clean, and the new lines lie in packages that are not. In milvus-backup 22 packages lose a library, and P falls. aws-fuzzy 43 stays with P.

### B4, fell with R, 14

- **Another library came, or came beside it**: livekit/livekit-cli 365 (two for one), ysomad/answersuck 98 (`fiber` for `gin`, and `go-json`
  with it), zmskv/feed-service 3 (`godotenv` came to a clean package that three import).
- **Something else was done as well**: TheHipbot/hermes 48 (−0.069: a new generated mock makes the package of mocks need five libraries more),
  tailscale/tailscale 17394 (`ts2021` begins to import a large package of the tree).
- **One for one, and the lines moved it**: noobaa/noobaa-operator 2143, skycoin/skycoin 2757, zoumo/mass 162 (L rises there).
- **The library is still needed, and lines were added**: hashgraph/solo-weaver 111, u-root/u-root 3436 (the package still imports it), xakepp35/pkg 31.
- **A library left, and new lines weigh more**: aws/amazon-cloudwatch-agent 282 (`runc` leaves three packages, needs part +0.0003, 162 new lines).
- **Clean code was deleted**: dgraph-io/badger 885, vmware/pinniped 395 (its own `multierror` went for the one of Kubernetes, which it had already).

B4, stayed, 3: caraml-dev/mlp 29 (no import changes), erraggy/oastools 90, influxdata/nifikop 57 (one for one).

With P 8 more fall: FranOis/machinery 1, arp242/goatcounter 30, google/cadvisor 2428, lvluu/webhook-notifier 81, lyft/atlantis 565,
metap-org/metap 75, openllb/hlb 232, stackrox/acs-fleet-manager 2389. Libraries left most of them, and no package became clean.
11 stay with P, among them databricks-sdk-go 59, where 47 packages lose a library.

### S3, the needs stay and `x` moves by more than 0.01, 2

- suyashkumar/dicom `b290e170` (R +0.025, P +0.049): the table of DICOM tags is generated again from another source and is 3195 lines longer. No import changes.
- suyashkumar/dicom `eb068820` (R +0.013): 305 lines of a mock are deleted.

Both are property 3 at work. So condition 4 and property 3 contradict each other: what one accepts, the other forbids.

### S3, the needs change, 9

What each deserves was written from its diff before `x` was looked at (`deserved.tsv`).

| Commit | What it did | Deserves | R | L | P |
| --- | --- | --- | --- | --- | --- |
| nps `167772ec` | the session code begins to use a new library | down | −0.0015 | −0.0011 | +0.0001 |
| nps `1f2763fd` | the session package begins to import two libraries | down | −0.0035 | −0.0027 | −0.0009 |
| nps `3f2e0de7` | six packages need `x/sys` or `lifecycle` more | down | −0.0013 | −0.0013 | −0.0026 |
| nps `94febc0f` | several libraries come | down | −0.0091 | −0.0078 | −0.0066 |
| nps `b9bfddd2` | the server begins to import a library | down | −0.0007 | −0.0007 | −0.0003 |
| docktail `cc2532fd` | four packages need `image-spec` more | down | −0.0168 | −0.0113 | −0.0002 |
| fosite `2b393b6b` | one mock library for another, and a new handler | neither | −0.0028 | −0.0021 | −0.0003 |
| plik `a02ae42d` | `osext` leaves the client | up | +0.0003 | +0.0003 | 0 |
| dicom `cb3864ef` | `x/exp` comes to three packages | down | −0.0409 | −0.0311 | −0.0209 |

P is wrong in `167772ec` and in `a02ae42d`.

## The scale

One tree for each of 59 repositories, 49 of C4 and 10 of S3. ascore gives no sub-metrics for go-resty/resty, which has one package.
No tree has a value of `boundaries` or `dead_code`.

| | R | L | P |
| --- | --- | --- | --- |
| Lower quartile | 0.102 | 0.229 | 0.012 |
| Median | 0.191 | 0.295 | 0.037 |
| Upper quartile | 0.341 | 0.409 | 0.095 |
| From 0.1 to 0.9 | 75 % | 97 % | 22 % |
| Rank correlation with outside libraries | −0.72 | −0.72 | −0.37 |
| with lines of code | −0.39 | −0.38 | −0.09 |
| with packages | −0.35 | −0.35 | −0.02 |
| with `coupling` | −0.03 | −0.03 | 0.15 |
| with `acyclicity` | 0.35 | 0.36 | 0.29 |
| with `depth` | 0.53 | 0.54 | 0.37 |
| with `fan_out` | 0.45 | 0.45 | 0.23 |
| with `main_sequence` | 0.18 | 0.19 | 0.07 |
| with `modularity` | −0.13 | −0.12 | 0.05 |

Weights by lines brought the count of libraries back: the last run had −0.41 for the mean over packages. The strongest tie to a part of the
score is `depth`, 0.53.

## What speaks against the measure

**1. It does not see the thing it is named after.** The protocol says that a library should be used in few places. `needed` follows the
imports to the end, so a wrapper changes nothing: whoever imports the wrapper needs the library. In datarobot-oss/cli 460 thirteen packages stop
importing `viper`, and one small package imports it for them. The needs of no package change. R rises by 0.003, and only because
the new lines lie in a light package. In emoss08/Trenova 781 seven packages give `golang-lru` over to a wrapper, and R moves by 0.00001. In 8 of the 53
pull requests of E a package drops an import and still needs the library. Isolation is seen only when the
interface lies in one package, the library in another, and only `main` joins them. OpenDiablo2 409 and gogpu/ui 210 did that.

**2. Half of the rises in E are not isolation.** In 17 of the 32 no package that stayed needs less or more. Only the number
of lines changed. Package `pkg` of anchore/grype 224 is new, needs one library and lifts R by 0.022, while the three packages that dropped `syft` still
need it. The needs changed in some package in 28 of the 53. So the 60 % of condition 2 is flattered.

**3. Lines are noise of the size of the signal.** In S3 the 129 commits that moved R without a change of needs moved it by 0.077 in all, and the
nine that changed needs by 0.077 too. A table of data in dicom moved it more than a new library in docktail. A regenerated mock, a comment and a
long function count as code that stands clear, or does not.

**4. Generated code decides for some trees.** Files that say "Code generated" and have an ordinary name are counted. In 7 of 59 trees they are over 20 % of the
lines. Without them hashicorp/terraform-ls goes from 0.273 to 0.182 and kubeflow/pipelines from 0.139 to 0.091. In mmcloughlin/avo they are 95 %.
In coder/coder one generated file of API documentation imports `swaggo/swag`. No single library in that tree costs more: without it R is 0.107, not 0.074.

**5. A file that is never built marks the whole tree.** ory/fosite keeps the usual `tools.go` in its root package, behind the build tag `tools`. It imports
`goveralls` and `mockgen`. Every package that imports the root is counted as needing both. Without the two files under such
tags R goes from 0.074 to 0.085. hajimehoshi/ebiten goes from 0.340 to 0.369. Nobody who builds these needs the libraries.

**6. One low package speaks for the tree.** In 33 of 58 trees the package whose own imports cost most has less than 5 % of the lines. In nsgo-dev/nsgo it is
`internal/crashreport`, with less than 0.1 % of the lines and 0.116 of R. In rasonyang/ai-native-callcenter it is `internal/obs`, 1.3 % of the lines and 0.107. This is right in one
sense: whoever imports such a package does get the library. But the same tree gets nearly the same number whether the logger is reached directly or through
one package, so the number blames the design that a maintainer is told to choose.

**7. At the low end nothing a maintainer does can be seen.** Of the 15 trees with the lowest R, none would gain more than 0.034 if its most
costly library vanished from all files. In stackrox/acs-fleet-manager 2389 `helm` left 22 packages, and R rose by 0.0002. In KAI-Scheduler 707
`kueue` left 63 packages, and R rose by 0.002, most of it from new lines. Of the 56 pull requests of B4, 18 moved R up by 0.005 or
more, half a point of a hundred. At the top one import decides: go-resty/resty is one package with one library, `golang.org/x/net`, and has 0.500.

**8. A program and a library are judged alike.** The five programs of S3 have 0.049, 0.150, 0.168, 0.178 and 0.326. The libraries have 0.074,
0.500, 0.644, 0.854 and 0.958. A program is there to join libraries, and nobody imports it. In root-gg/plik the package `server/common` alone costs 0.275, because most of the
tree imports it. Ten trees say little, but the gap is wide, and a list sorted by this number would sort by kind first.

**9. The unit is still wrong outside three hosts.** Kubernetes is one project with many module names. Counted as one, kubernetes-sigs/gateway-api goes from 0.414 to
0.494, apache/apisix-ingress-controller from 0.095 to 0.141 and open-policy-agent/gatekeeper from 0.153 to 0.196. The rule that a library is a repository cannot see it. `golang.org/x` is split the same way.

Known, and named in the protocol: a copied library raises `x`, a library that brings twenty others counts as one, deleted clean code lowers `x`.

## Verdict

The hypothesis falls. The arithmetic is sound: the cut no longer matters, the named cases go right, and in the eight commits of S3 that deserve a direction R
and L took it. But pull requests that say they isolate a library lower the number in more than a third of the cases, against one in ten
allowed. Those that say they remove one lower it in a quarter. No reading of the small moves saves conditions 2 and 3, and another falling function `g`
is unlikely to: R and L fall in the same pull requests of E. What fails is what is counted. `needed` cannot see that a library is kept in one place, and
lines let any other change speak as loud as the one that was meant.
