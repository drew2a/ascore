# Results: how many packages touch an outside library

To measure again, from the repository root:

```sh
cargo build --release
cd notes/calibration/outside-libraries/direct
python3 properties.py
python3 measure.py SCRATCH SCRATCH_ISOLATION SCRATCH_EXPOSURE stage1
python3 conditions.py stage1
python3 measure.py SCRATCH stage2
python3 conditions.py
```

The paths must be absolute and the directories must exist. SCRATCH_ISOLATION and SCRATCH_EXPOSURE are the scratch directories of the two earlier
runs, with the clone of client-go in `D/client-go`. The commits of S4 need clones in `SCRATCH/S/OWNER_NAME`. It needs `gh` logged in. One tree: `python3 direct.py DIRECTORY`.

Hypothesis and conditions: `../protocol-direct.md`. Lists, and how the protocol was read where it is silent: `queries.md`.
Measured on 30 December 2026. No candidate was changed or added.

**Stage 1 did not stop the check, by one candidate of four. On stage 2 no candidate meets the six conditions, so the protocol selects none.**
RK misses 2, 4 and 5. RF misses 2 and 4. PK and PF miss 2, 3, 4 and 5. All four miss condition 2, the one about isolation.

# Stage 1

## The properties

Properties 1 to 3 are true, on paper and in 2000 random trees with each candidate.

1. **Monotone.** Each term of the sum is a fixed weight times `g(d)`, and `g` does not rise. For PK and PF it says "never lowers" and no more: a
   package that goes from six libraries to one does not move them.
2. **Local.** An import inside the tree is not in `d`. One package changes one term, and that moves by at most its weight, since `g` lies between 0 and 1.
3. **A new package pulls `x` towards its own value.** With total weight `S` and a new weight `s`, the new `x` is `(S x + s g) / (S + s)`.
   For F it holds for a new package only. A new file in an old package pulls `x` towards the value of that package.

### The condition of property 4

`k` packages with `d_i` libraries give up one library each, and a new package with `w` libraries comes. `x` is the value before. `x` rises exactly when the
gain is above the price:

| Candidate | Gain | Price |
| --- | --- | --- |
| RK | sum of `1 / (d_i (d_i + 1))` over the `k` packages | `x - 1 / (1 + w)` |
| RF | the same, each times the files of the package | the files of the new package times `x - 1 / (1 + w)` |
| PK | how many of the `k` had no other library | `x` |
| PF | the files of those packages | the files of the new package times `x` |

The formula agreed with the measured direction in all 2000 random trees. What follows from it, for a wrapper that imports one library and nothing else:

- RK always rises when `x` is 0.5 or less. Above that it depends on the packages that are freed. One package with one library is enough. At `x = 0.7`
  three packages with three libraries are needed.
- PK rises if one package becomes clean. If none does, it falls, unless `x` is 0.
- If the wrapper goes into a package that is there already, that package loses `1 / ((d + 1)(d + 2))`, or nothing if it imported the library before.
- In the 57 trees of the scale a pure wrapper for one library was reckoned for each library of each tree, 1918 pairs. RK rises in 1421, 74 %, and does not in the rest.

It fails in these real cases, by RK if nothing else is said:

| Pull request | What was freed | Gain | Price |
| --- | --- | --- | --- |
| dotvezz/mak-cache 15 | one package, 3 to 2 | 0.083 | 0.417 |
| VKCOM/statshouse 1754 | one package, 4 to 2 | 0.133 | 0.534 |
| kubernetes-sigs/gcp-filestore-csi-driver 932 | one package, 4 to 3 | 0.050 | 0.108 |
| tta-lab/ttal-cli 271 | one package, 6 to 5 | 0.024 | 0.188 |
| kkohtaka/kubernetesimal 313 | one package, 6 to 5 | 0.024 | 0.043 |
| Dankosik/nilshift 298 | one package, 4 to 1 | 0.300 | 0.425 |
| datarobot-oss/cli 460, by PK | 13 packages, none becomes clean | 0 | 0.169 |

The last three with RK are from stage 2.

### Moves that a reader would call wrong

All are in `properties.py`. The protocol accepts by name: the cut into packages (for K), a library that moves to a package with many, copied code, a library that
brings others, a split of a module, a new package that pulls `x`. These it does not accept:

| Move | RK | RF | PK | PF |
| --- | --- | --- | --- | --- |
| Every library goes behind one package that only renames its types, and the others use those | 0.194 to 0.792 | same | 0 to 0.750 | same |
| A library moves from the program to the core that everybody imports | stays, 0.875 | stays | stays | stays |
| One of four libraries of a package goes behind a wrapper, eight clean packages beside | 0.911 to 0.875 | same | 0.889 to 0.800 | same |
| Two packages give a library to a wrapper, and the wrapper gets a package of mocks | 0.733 to 0.690 | same | 0.600 to 0.429 | same |
| A clean file is cut into ten files | stays | 0.583 to 0.924 | stays | 0.500 to 0.909 |
| A file of a package with five libraries is cut into ten | stays | 0.583 to 0.242 | stays | 0.500 to 0.091 |
| One library is replaced by three repositories of one project | 0.750 to 0.625 | same | stays | stays |
| A package with six libraries gets rid of five | 0.571 to 0.750 | same | stays, 0.500 | stays |

"Same" means that RF has the numbers of RK, and PF those of PK. The third and the fourth row are property 4 failing.

## The old sets

| Set | Compared | RK rose, fell, stayed | RF | PK | PF |
| --- | --- | --- | --- | --- | --- |
| E | 53 | 23, 10, 20 | 30, 9, 14 | 10, 12, 31 | 14, 16, 23 |
| B4 | 56 | 39, 5, 12 | 36, 8, 12 | 13, 5, 38 | 15, 10, 31 |
| C4 | 49 | 0, 0, 49 | 0, 0, 49 | 0, 0, 49 | 0, 0, 49 |
| S3 | 300 | 4, 9, 287 | 6, 12, 282 | 3, 4, 293 | 4, 9, 287 |

**The stop rule.** E must rise in at least half and fall in at most one of five. RK rises in 43 %, PK in 19 % and PF in 26 %, so these three fail. RF rises in 57 % and
falls in 17 %, so the check goes on. RF carries it alone, and 8 of its 30 rises are in pull requests where no package that stayed imports fewer libraries.

## The named cases

| Case | RK | RF | PK | PF |
| --- | --- | --- | --- | --- |
| EdgeSync 23, should rise | 0.865 to 0.858 | 0.660 to 0.731 | 0.788 to 0.757 | 0.518 to 0.573 |
| go-rapidsnark 15, should rise | 0.781 to 0.717 | 0.737 to 0.754 | 0.625 to 0.500 | stays, 0.526 |
| datachainlab/cross 39, should rise | 0.315 to 0.433 | 0.272 to 0.352 | 0.040 to 0.116 | 0.013 to 0.044 |
| lefthook 813, should not fall | stays | stays | stays | stays |
| confluent-kafka-go `d98c1432`, should fall | 0.837 to 0.835 | 0.722 to 0.719 | stays | stays |
| client-go `a0dfb23a`, should stay | stays | stays | stays | stays |
| Ethernal-Tech/blade-legacy 112 | +0.020 | +0.010 | +0.008 | +0.003 |
| datarobot-oss/cli 460 | +0.022 | +0.027 | -0.002 | -0.002 |
| rusq/slackdump 493 | +0.001 | +0.002 | -0.001 | -0.001 |
| mini-maxit/backend 180 | +0.019 | +0.004 | stays | stays |
| gork-labs/gork 2 | -0.076 | -0.074 | -0.160 | -0.025 |

RK takes two of the three that should rise the wrong way. Only RF has all six right. The case that began this protocol, blade-legacy 112, goes up with all four.

## Every fall in E

- AndreZiviani/aws-fuzzy 43, all four: the code of `granted` is taken over into two new packages with nine and six libraries. A real loss.
- keptn-contrib/dynatrace-service 457, all four: the adapter for cloud events goes into a clean package, and no other package gives the library up.
- gork-labs/gork 2, all four: four routers get an adapter package each, as the title says. `pkg/api` begins to import two libraries, and four more new packages have one or two.
- d0ugal/graith 1218, RK, RF and PF: two repositories of one project come for one library.
- eschercloudai/unikorn 19, all four: a new package that imports two libraries. Nobody gives anything up.
- writer/cerebro 160, RK, RF and PF: two packages begin to import `pgx`.
- scroll-tech/scroll 186, RK, PK and PF: a wrapper of `viper` is added, and nobody uses it yet.
- dotvezz/mak-cache 15, VKCOM/statshouse 1754 and gcp-filestore-csi-driver 932, RK and PK (the last one PF too): isolated as the title says, and property 4 fails.
- datarobot-oss/cli 460, emoss08/Trenova 781, kai-scheduler/KAI-Scheduler 707 and rusq/slackdump 493, PK and PF: a wrapper or another package with a library comes, and too few
  packages become clean. In KAI-Scheduler generated clients come with it.
- Statiko-dev/Statiko 12, Tei1988/cderun 302 and outscale/packer-plugin-outscale 246, RF and PF: **no import changes**. One file more in a package with libraries.
- smartcontractkit/chainlink-stellar 118, PF: one library for another, and a file more.

# Stage 2

## The sets

| Set | Chosen | Compared | Skipped | No `go.mod` |
| --- | --- | --- | --- | --- |
| E2 | 100 | 64 | 29 | 7 |
| B5 | 90 | 58 | 28 | 4 |
| C5 | 55 | 48 | 3 | 4 |
| S4 | 300 | 270 | 0 | 30 |

S4 has nine repositories and not ten. xormplus/xorm has no `go.mod` of its own, and I saw it too late (`queries.md`).

## The six conditions

| Condition | RK | RF | PK | PF |
| --- | --- | --- | --- | --- |
| 1. C5: `x` the same, 90 % asked | 47 of 48 | 47 of 48 | 48 of 48 | 47 of 48 |
| 1. largest move, 0.01 allowed | 0.0009 | 0.0049 | 0 | 0.0003 |
| 1. | met | met | met | met |
| 2. E2, 64: rose, 50 % asked | 30, 47 % | 33, 52 % | 18, 28 % | 23, 36 % |
| 2. fell; rises for one fall, 2 asked | 15; 2.0 | 22; 1.5 | 15; 1.2 | 26; 0.9 |
| 2. | **not met** | **not met** | **not met** | **not met** |
| 3. B5, 58: rose, 50 % asked | 35, 60 % | 35, 60 % | 21, 36 % | 22, 38 % |
| 3. fell; rises for one fall, 3 asked | 5; 7.0 | 5; 7.0 | 3; 7.0 | 6; 3.7 |
| 3. | met | met | **not met** | **not met** |
| 4. S4, 259 commits, no `d` changes, same packages: moved | 0 | 9 | 0 | 9 |
| 4. 8 commits, packages only come or go: above 0.01 | 4 | 4 | 6 | 6 |
| 4. largest move of the 267 | 0.039 | 0.017 | 0.083 | 0.027 |
| 4. | **not met** | **not met** | **not met** | **not met** |
| 5. S4, 3 other commits: right, 90 % asked | 2 | 3 | 2 | 2 |
| 5. | **not met** | met | **not met** | **not met** |
| 6. `x` from 0.1 to 0.9, of 57, half asked | 50 | 51 | 45 | 32 |
| 6. between the quartiles, 0.15 asked | 0.322 | 0.255 | 0.465 | 0.311 |
| 6. with the number of libraries, below 0.8 | -0.45 | -0.56 | -0.42 | -0.41 |
| 6. with `coupling`, below 0.5 | -0.14 | -0.18 | -0.14 | -0.14 |
| 6. with `fan_out`, below 0.5 | 0.04 | 0.23 | 0.01 | 0.07 |
| 6. | met | met | met | met |

**How near it is.** RK misses condition 2 by two rises, and the ratio stands exactly on its limit. It is flattered, not unlucky: see objection 1.

**Condition 4 fights property 3.** A new package moves `x` by its share, and property 3 accepts that. In a tree with 8 to 13 packages the share is above 0.01 at once. All
moves above the limit with RK are in dropbox/goebpf. RF and PF fail the first part by themselves, and no reading saves them there.

**Condition 5 is worth little.** It rests on three commits of two repositories.

| Commit | What it did | Deserves | RK | RF | PK | PF |
| --- | --- | --- | --- | --- | --- | --- |
| goebpf `157726b5` | an example gives up `juju/errors` | up | +0.0625 | +0.0227 | +0.1250 | +0.0455 |
| im-server `ae5ff490` | two packages take a library, a new command comes with two | down | -0.0063 | -0.0118 | -0.0099 | -0.0221 |
| im-server `f49b770d` | the group service takes `x/time`, a clean package of one file comes | down | **+0.0007** | -0.0020 | **+0.0031** | **+0.0024** |

## The cases that go against the expectation

### C5, moved, 1

ogen-go/ogen 1690: the generator begins to import `goldmark`. The title says "feat", and the move is right.

### E2, fell with RK, 15

- **Isolated as the title says, and property 4 fails**: Dankosik/nilshift 298, kkohtaka/kubernetesimal 313, tta-lab/ttal-cli 271. One package gives the
  library to a new one. abhinav/git-spice 140 (-0.014): `go-github` leaves the root package. The new forge package needs three libraries, the old one needed one.
- **The wrapper is there, and nobody has moved to it**: C-Hipple/code-review-server 337 (four packages still import `go-github`), runvoy/runvoy 16.
- **The wrapper needs more than the library**: kubernetes-sigs/karpenter 1801 (three packages drop `prometheus` for the metrics library of another project, seven others take that library),
  zalando-incubator/cluster-lifecycle-manager 652 (the wrapper of `client-go` takes three libraries), why444216978/gin-api 16 (`pkg/errors` comes with it).
- **New packages with libraries come, for a part of the project itself**: xraph/loomplane 3, grafana/cloudcost-exporter 534, cyrinux/ichor 786 (the package for Helm imports two YAML libraries and not Helm),
  spacelions/zhongkui 156 (one package is cut in three, and two of the three import `bun`).
- **The cut**: heawoodhq/heawood 4 (-0.015): six packages take the place of four, and two of them import the AWS library instead of one.
- **A mock**: docker-archive/compose-cli 764. The interface was made to be mocked, and the mock imports `golang/mock`.

E2, stayed with RK, 19. In 18 no package imports another set of libraries and none comes or goes: StephanMeijer/whatsapp-mcp 63, arran4/image-formula-find 31, beatlabs/patron 1619,
bigstack-oss/bigstack-dependency-go 81, botopsy/hclaro 211 (it has no library at all), cloudnative-pg/cnpg-i-machinery 87, datvtph41107/bdspro 185, edgelesssys/constellation 2669,
epoch-fresh-2026/LLMGateway 53, googleapis/mcp-toolbox 2060, ionorg/ion-sdk-go 66, kubescape/storage 267, liu1700/orlop 11, matthewsong18/prediction-platform 3, migalabs/goteth 39,
raystack/optimus 294, shanbay/gobay 557, skycoin/skywire 3198. In BasaltDBHq/BasaltDB 44 a package changes its place.
An interface that is put into the package of its library changes no import of a package.

E2, fell with RF, 22. With 8 of them no `d` and no package changes, only files: whatsapp-mcp 63, image-formula-find 31 (-0.010), patron 1619, bdspro 185, storage 267, orlop 11, goteth 39, skywire 3198.
BasaltDB 44 falls by files too. leg100/otf 61 and dervgen/solum 35 rise with RK: a wrapper with one library in a tree below 0.5, and three new packages. The other 11 are among the 15 above.

E2, fell with PK, 15, or PF, 26, and not named above: mioxin/kartg 13, srl-labs/containerlab 416, BasaltDB 50, Vonage/gosrvlib 73, conforma/cli 879, kagent-dev/kagent 2274. Libraries left packages in all six,
and too few became clean.

### B5, fell with RK, 5

- OutOfStack/game-library 79 (-0.018): the validation library goes, and the package of the models begins to import three libraries.
- fatal10110/acis_golang 408: one logger for another in seven packages, and one more package begins to log.
- hashicorp/terraform-plugin-sdk 1106: the package `tools`, with one library, is deleted. In a tree at 0.439 it was better than the mean.
- kubernetes/cloud-provider-vsphere 847: `controller-runtime` leaves three packages, and two new ones come with three libraries.
- percona/percona-backup-mongodb 1080: `cobra` and `viper` come for `kingpin`.

With RF suzuki-shunsuke/ghtkn 580 falls in the place of vsphere 847. With PF dsx-ai-factory/topograph 371, goshs-labs/goshs 99 and raystack/optimus 696 fall as well.
B5, stayed with RK, 18: one library for one other in 12, and no package that changes its imports in the other 6.

### S4, packages only come or go, above 0.01 with RK, 4

All in dropbox/goebpf, which has 8 to 12 packages: `72edb057` (-0.039, an example that imports `netlink`), `719dc2aa` (+0.019, an example), `0d8aad31` (+0.015, a package for tests), `5c864ee7` (+0.013, a generator).
With RF `f3c6cbfe` moves by -0.010 and changes no import.

## The scale

One tree for each of 57 repositories, 48 of C5 and 9 of S4. No tree has a value of `boundaries` or `dead_code`.

| | RK | RF | PK | PF |
| --- | --- | --- | --- | --- |
| Lower quartile | 0.440 | 0.310 | 0.143 | 0.073 |
| Median | 0.597 | 0.415 | 0.346 | 0.165 |
| Upper quartile | 0.761 | 0.565 | 0.608 | 0.385 |
| From 0.1 to 0.9 | 88 % | 89 % | 79 % | 56 % |
| Rank correlation with outside libraries | -0.45 | -0.56 | -0.42 | -0.41 |
| with packages | -0.15 | -0.24 | -0.14 | -0.13 |
| with files | -0.11 | -0.28 | -0.09 | -0.15 |
| with `acyclicity` | 0.07 | 0.22 | 0.05 | 0.14 |
| with `coupling` | -0.14 | -0.18 | -0.14 | -0.14 |
| with `depth` | 0.17 | 0.29 | 0.13 | 0.15 |
| with `fan_out` | 0.04 | 0.23 | 0.01 | 0.07 |
| with `main_sequence` | 0.19 | 0.09 | 0.19 | 0.12 |
| with `modularity` | -0.24 | -0.34 | -0.22 | -0.25 |

The scale is the strong side. It is wide and repeats no part of the score.

## What speaks against the measure

**1. Nearly half of the rises in E2 are not isolation.** In 13 of the 30 rises with RK no package gives up a library. New clean packages came, and the mean rose. In bokwoon95/go-structured-query 4 (+0.125, the largest rise)
three packages come, two of them clean. In hearth 505 two adapters are moved about. In leg100/otf 61 a new package with `go-github` lifts RK, because the tree was below 0.5. Rises in
which some package has fewer libraries are 17 of 64, against 15 falls. The search is a part of the reason: many titles name a service, GitHub or Slack, that is reached without a library.
But 19 of the 64 do not move at all, and in 18 of them no import of any package changed.

**2. A package that only renames what the library offers is paid like a real wrapper.** The callers stop importing and stay bound to every type. This is not a trick on paper: `viperx` in
datarobot-oss/cli 460 is in good part a list such as `GetString = viper.GetString`. It hides the calls that write, which was its aim, and 13 packages rose for it. Taken to the end, one package `deps` that renames everything would lift argoproj/argo-workflows from 0.405 to 0.994, ory/kratos from
0.215 to 0.974 and kserve/kserve from 0.344 to 0.982. A value can also go round without any name: a caller that gets a client from a constructor of the tree uses the library and does not import it.
The protocol does not accept this by name.

**3. The number asks the maintainer to work in the wrong place.** Dropping a library gives `1 / (d (d + 1))`: 0.5 for a package with one library, 0.009 for a package with ten. That is 55 times less for the package that needs it most. In cluster-lifecycle-manager 652
the package `provisioner` drops `client-go`, from ten to nine, and that is worth 0.0004 of the 23 packages. With P it is worth nothing until the last library goes. Of the 5793 packages in the 57 trees 9 % have five libraries or more.

**4. It does not ask who imports the package.** Property 2 is at fault here. A library in `main` costs what it costs in the core that everybody imports. A move from the one to the other leaves all four candidates where they were. The people who
wrote the titles of E and E2 speak of a core that should be free.

**5. Examples, tests and tools decide for small trees and some large ones.** hatchet-dev/hatchet has 0.661. Without its packages of examples and tests it has 0.485. In wagslane/go-rabbitmq 7 of 13 packages are examples and tools: 0.885 with them and 0.750 without.
danielgtaylor/huma goes the other way, 0.667 to 0.775. In S4 every move of goebpf above 0.01 is an example, a test or a generator. An example that shows a second library lowers the score of the library it explains.

**6. A program and a library are judged alike.** The four libraries of S4 have 0.861, 0.885, 0.900 and 0.944. The five programs have 0.517, 0.581, 0.623, 0.720 and 0.721. No program reaches a library. The last run saw the same with another measure.

**7. Generated code matters less than before.** Whole packages of generated code are over a tenth of the packages in 7 of the 57 trees. The largest effect is botlabs-gg/yagpdb, 0.544 to 0.604 without them. All others move by 0.025 or less. In the pull requests a mock still speaks, compose-cli 764.
Files behind a build tag for tools move one tree by 0.03, cloudflare/pint, and no other by more than 0.006.

**8. With files the noise is back.** RF was the only candidate that passed stage 1. In E2 8 of its 22 falls change no import. A clean file cut into ten lifts it. So the weight that made the named cases right is the one a formatter can move.

Known, and named in the protocol: the cut into packages, copied code, a library that brings twenty others, a new package that pulls `x`.

## Verdict

The hypothesis falls. No candidate meets the conditions, and all four miss the one that the protocol was written for. The count of direct imports does see what `needed` could not: blade-legacy 112 rises now, documentation leaves it still, and
a removed library lifts RK seven times for each fall. As a measure of removed libraries it is sound. As a measure of isolation it is not: a wrapper joins the mean as one more package that touches a library, so the act that should be rewarded is
charged for, and new clean packages that isolate nothing are paid. This comes from the mean over packages and not from `g`, since RK, RF, PK and PF all fail there.
