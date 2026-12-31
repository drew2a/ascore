# Results: exposure that fades with distance

To measure again, from the repository root:

```sh
cargo build --release
cd notes/calibration/outside-libraries/decay
python3 properties.py
python3 measure.py SCRATCH SCRATCH_DIRECT SCRATCH_ISOLATION SCRATCH_EXPOSURE old
python3 conditions.py old
python3 measure.py SCRATCH trees
python3 measure.py SCRATCH values
python3 surgery.py SCRATCH
python3 conditions.py
python3 objections.py SCRATCH
```

The paths must be absolute, and SCRATCH/reports, SCRATCH/git and SCRATCH/S must exist. The other three are the scratch directories of the earlier runs. The commits of S5 need
full clones in `SCRATCH/S/OWNER_NAME`. It needs `gh` logged in. One tree: `python3 decay.py DIRECTORY`.

Hypothesis and conditions: `../protocol-decay.md`. Lists, and how the protocol was read where it is silent: `queries.md`. Measured on 30 and 31 December 2026. No candidate was changed or added.

**No candidate meets the six conditions, so the protocol selects none.** H50 misses only condition 2. H25 misses 2 and 4, Q50 misses 2, 3 and 6, Q25 misses all but the first.
All four miss condition 2, the one about isolation, as in the last run. No other value of alpha would have met it.

# The mathematics

## What cannot be had together

**The three wishes cannot all hold if III means that every improvement in every tree raises the number.** The step with `F = E` proves that and is right. Let `E'` be `E` with an improvement. By II `x(E ⊕ E') ≤ x(E)`, and
by I `x(E) = x(E ⊕ E)`. So in a tree that holds the same part twice, an improvement of one copy raises nothing.

**The two sentences after it do not follow.** "An improvement in the better part then raises nothing" and "such a number is ruled by the worst part, like a maximum" are said of any `E` and `F`. The proof has only an upper bound there,
`x(E ⊕ F) ≤ min(x(E), x(F))`. The number may lie below the bound, and then the better part can still raise it. And III as it is written, "an improvement anywhere *can* raise the number", is weaker than what the proof refutes.

*The counterexample.* Take all connected pieces of the graph, that is, connected sets of its edges, and call two pieces the same kind when they differ only in the names of the nodes. Let `x = 1 / (1 + the number of kinds)`.

- I holds. A second copy brings no new kind.
- II holds. Every old piece is still there when packages or libraries are added, also when they are tied to the old ones.
- III holds wherever the improved part is not found a second time in the tree. When an import goes from `F`, no new kind comes, and the kind "all of `F`" is gone, unless it is found elsewhere.

`properties.py` tried 400 pairs of small trees. I and II failed in none. In 174 pairs neither part lies within the other. In 171 of them an import dropped from the *better* part raised the number, and in none was the number that of the worse part.
In the other 3 the same piece stands twice, which is the case that the proof covers. Nobody would want this number: it is not a measure of anything. But it has the three wishes in the words of the protocol, and it is no maximum.

*What repairs it.* Add a fourth wish: `x(E ⊕ F)` depends only on `x(E)` and `x(F)`, and does not fall when one of them rises. Let `x(E) ≤ x(F)`. Then `x(E ⊕ F)` is at least `x(E ⊕ E)`, which is `x(E)` by I, and it is at most `x(E)` by II. So it is the minimum, and the
sentence about the maximum is true.

**What rests on it.** The dropped conditions do not need the theorem, and it does not reach them. They said that a commit which only adds packages moves `x` by at most 0.01. II is about one direction only and has no 0.01 in it. What justifies the drop is simpler:
in a mean over `N` packages a new one with value `g` moves `x` by `(g - x) / (N + 1)`, which is above 0.01 in a small tree unless `g` is near `x`. That holds for H. So the drop stands, on another ground.

**"A mean has I and III" is false for Q.** With two copies side by side `Σ a`, `N` and `L` all double, so `Σ a / (N · L)` halves. A small tree goes from 0.293 to 0.500 with Q25. Q rises when a tree grows by parts that share nothing, however bad they are. It gives up I
as well as II. ascore's `coupling` divides by the square of the size and does the same. H has I.

## Removing an import

"Removing an import never raises an entry of the matrix, and adding one never lowers it" is true. Every path that is left was there before, and `alpha^(d-1)` does not rise with `d` for alpha from 0 to 1. In 2000 random graphs no entry fell when an import came,
and no candidate rose, with the packages and libraries fixed.

The last words carry more than they seem to. When the import that goes is the last one of its library, `L` falls as well. H does not mind. Q does: it rises only if the library was used more than the average library. See condition 3.

## The two worked cases

**A real wrapper.** The `k` entries go from 1 to alpha, as the protocol says. It leaves out three things. The wrapper is a new row with an entry of 1. Packages that reached the library through the `k` move one step away too. And nothing is said of `x`:

- H rises when the `k` packages gain more than `x - 1/2`. It always rises when `x` is at most 0.5. Two packages with four libraries beside eight clean ones: H25 falls from 0.840 to 0.816.
- Q always rises when `k (1 - alpha) ≥ 1`. So for alpha 1/4 and 1/2 and `k ≥ 2` it cannot fail. The wrapper half of condition 4 tests nothing for Q.

**The package `deps`.** It takes every entry to alpha if every package imports it, and "3 to `100 · alpha`" is right for 100 libraries. For few libraries the punishment is a reward. A package that imports `deps` ends with an exposure of `alpha · L`, whatever it had. It had at least 1. So:

- with `L ≤ 1 / alpha`, 4 libraries for H25 and 2 for H50, no package loses, and only the new row can pull H down;
- with one library the hub and the wrapper are the same graph, and condition 4 asks for opposite answers;
- Q ends near `1 - sqrt(alpha)`, 0.50 for Q25 and 0.29 for Q50. A tree below that level is raised by the hub.

| 40 packages, each with 3 libraries of | H25 | H50 | Q25 | Q50 |
| --- | --- | --- | --- | --- |
| 4 | 0.250 to 0.493 | 0.250 to 0.330 | 0.134 to 0.482 | 0.134 to 0.284 |
| 5 | 0.250 to 0.438 | 0.250 to 0.283 | 0.225 to 0.482 | 0.225 to 0.284 |
| 12 | 0.250 to 0.246 | 0.250 to 0.141 | 0.500 to 0.482 | 0.500 to 0.284 |
| 100 | 0.250 to 0.038 | 0.250 to 0.019 | 0.827 to 0.482 | 0.827 to 0.284 |

## Moves that a reader would call wrong

These the protocol does not accept by name.

| Move | H25 | H50 | Q25 | Q50 |
| --- | --- | --- | --- | --- |
| A package that only forwards is put between a core with 3 libraries and its 10 users | 0.542 to 0.770 | 0.386 to 0.530 | 0.436 to 0.605 | 0.261 to 0.423 |
| The core imports a package that only renames its 3 libraries | the same | the same | the same | the same |
| Two packages give one of 4 libraries to a wrapper, 8 clean packages beside | 0.840 to 0.816 | 0.840 to 0.813 | rises | rises |
| One package gives one of 2 libraries to a wrapper, 8 clean packages beside | 0.926 to 0.894 | 0.926 to 0.890 | 0.667 to 0.665 | 0.667 to 0.646 |
| One of two ways to the same library is cut | stays | stays | stays | stays |

In 1527 random graphs a forwarding package raised H25 in 1521 and Q25 in all. One right move that the ends could not see does work: the core gets an interface and an adapter, H25 0.650 to 0.767.

# The old sets, a first look

| Set | | H25 | H50 | Q25 | Q50 | H0 | H1 | Q0 | Q1 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| E2, 64 | rose, fell | 32, 15 | 32, 15 | 37, 9 | 36, 10 | 30, 15 | 25, 20 | 32, 12 | 30, 14 |
| B5, 58 | rose, fell | 34, 7 | 35, 6 | 16, 24 | 17, 23 | 35, 5 | 34, 6 | 13, 26 | 19, 19 |
| C5, 48 | rose, fell | 0, 1 | 0, 1 | 1, 0 | 1, 0 | 0, 1 | 0, 1 | 1, 0 | 1, 0 |

| Case | H25 | H50 | Q25 | Q50 |
| --- | --- | --- | --- | --- |
| datarobot-oss/cli 460 | 0.382 to 0.400 | 0.311 to 0.323 | 0.641 to 0.658 | 0.563 to 0.577 |
| Ethernal-Tech/blade-legacy 112 | 0.285 to 0.286 | stays at 0.210 | 0.699 to 0.701 | 0.591 |
| rusq/slackdump 493 | 0.322 to 0.320 | 0.269 to 0.265 | 0.718 to 0.717 | 0.654 to 0.651 |
| mini-maxit/backend 180 | 0.373 to 0.375 | 0.332 to 0.325 | 0.569 to 0.573 | 0.500 to 0.495 |
| gork-labs/gork 2 | 0.713 to 0.553 | 0.650 to 0.470 | 0.594 to 0.645 | 0.557 to 0.591 |
| danmestas/EdgeSync 23 | 0.627 to 0.740 | 0.513 to 0.669 | 0.744 to 0.790 | 0.671 to 0.750 |

H0 is the RK of the last run, and all its numbers came out the same.

# The new sets

| Set | Chosen | Compared | Fewer than 20 Go files | No `go.mod` | No Go file changed |
| --- | --- | --- | --- | --- | --- |
| E3 | 96 | 68 | 22 | 6 | 0 |
| B6 | 107 | 78 | 22 | 6 | 1 |
| C6 | 55 | 49 | 4 | 2 | 0 |
| S5, commits that change an import | 63 | 58 | 5 | 0 | 0 |

In 28 of the 68 of E3 a package lost a direct import and none gained one (`isolated.tsv`, written before a candidate was computed).

## The six conditions

H0 to Q1 are the ends. They cannot be chosen.

| Condition | H25 | H50 | Q25 | Q50 | H0 | H1 | Q0 | Q1 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1. C6: the same, of 49 | 49 | 49 | 49 | 49 | 49 | 49 | 49 | 49 |
| 1. | met | met | met | met | met | met | met | met |
| 2. E3: rose, 34 of 68 asked | 35 | 31 | 44 | 43 | 30 | 22 | 41 | 34 |
| 2. fell; rises for one fall, 2 asked | 23; 1.5 | 27; 1.1 | 14; 3.1 | 15; 2.9 | 22; 1.4 | 28; 0.8 | 9; 4.6 | 16; 2.1 |
| 2. isolated: rose, 26 of 28 asked | 24 | 20 | 24 | 23 | 24 | 11 | 25 | 14 |
| 2. | **not met** | **not met** | **not met** | **not met** | not met | not met | not met | not met |
| 3. B6: rose, 39 of 78 asked | 42 | 41 | 22 | 27 | 40 | 39 | 20 | 26 |
| 3. fell; rises for one fall, 3 asked | 8; 5.3 | 9; 4.6 | 29; 0.8 | 24; 1.1 | 9; 4.4 | 10; 3.9 | 29; 0.7 | 24; 1.1 |
| 3. | met | met | **not met** | **not met** | met | met | not met | not met |
| 4. hub: did not raise, 53 of 58 asked | 50 | 54 | 49 | 54 | 0 | 58 | 0 | 58 |
| 4. wrapper: raised, 49 of 54 asked | 54 | 53 | 54 | 54 | 54 | 45 | 54 | 53 |
| 4. | **not met** | met | **not met** | met | not met | not met | not met | met |
| 5. S5: right, 53 of 58 asked | 56 | 56 | 52 | 54 | 55 | 49 | 49 | 48 |
| 5. | met | met | **not met** | met | met | not met | not met | not met |
| 6. from 0.1 to 0.9, 30 of 59 asked | 57 | 56 | 58 | 58 | 53 | 55 | 56 | 56 |
| 6. between the quartiles, 0.15 asked | 0.274 | 0.242 | 0.163 | 0.173 | 0.332 | 0.213 | 0.145 | 0.214 |
| 6. with the number of libraries, below 0.8 | -0.56 | -0.52 | 0.48 | 0.44 | -0.54 | -0.47 | 0.41 | 0.29 |
| 6. with `coupling`, below 0.5 | 0.03 | -0.00 | 0.38 | 0.38 | 0.07 | -0.03 | 0.44 | 0.34 |
| 6. with `fan_out`, below 0.5 | -0.11 | -0.09 | **-0.62** | **-0.57** | -0.14 | -0.05 | -0.59 | -0.38 |
| 6. | met | met | **not met** | **not met** | met | met | not met | met |

**Condition 5 is easier than it looks.** In 32 of the 58 commits no package changes its set of libraries. They deserve "neither", and all candidates have all of them. Of the 26 with a direction H25 and H50 have 24, Q50 22 and Q25 20.
Without the 6 commits in which only new packages bring a library, H25 and H50 have 19 of 20, Q50 17 and Q25 15.

**The fading does a part of its work.** At alpha 1 the isolated ones of E3 rise in 11 of 28. At alpha 1/4 they rise in 24. The hub raises all trees at alpha 0 and 8 of 58 at alpha 1/4. But alpha 0 already has the 24, so against the last measure
nothing is gained on isolation, and only the hub is answered.

# The cases that go against the expectation

## C6

None. Nothing moved.

## E3, isolated, and not raised

- Aur0ra-m/APIKiller 4 (all four fall, H25 -0.087): the old code is deleted, many clean packages with it. That the root gives up `viper` does not count beside it.
- avakarev/go-util 39 (all four, H25 -0.024): `zerolog` goes from the GORM package into one of its own, as the title says. The new package needs GORM as well, and only one package is freed.
- muthuishere/cljgo 127 (H25 -0.0003, H50): SQLite and `pgx` leave the central package for a new one that only two packages use. As right as a move can be. The new row costs more.
- xallor-ai/xallor-remote 40 (H25 -0.006, H50): SQLite goes into a storage package. A test fixture with `coder/websocket` comes too.
- GoCodeAlone/workflow 744 (Q25 -0.0007, Q50): three packages give up the AWS SDK, and a package with two libraries is deleted. One library less in the tree, so Q falls.
- mogenius/mogenius-operator 227 (Q25 -0.006, Q50): the last use of `gin` goes, as the title says, and Q falls for it.
- elevran/stern 85 (H50 -0.003): four packages stop importing `go-github`, the clearest isolation in the set. Another package begins to import the wrapper and reaches three libraries through it, and that costs more than the four gain.
- leguminosa/kestrel 1 (H50 -0.002): one package gives `mux` to a wrapper.
- openshift/installer 7488 (H50 -0.0002): one package gives up `terraform-exec`, and the inner imports are laid anew.
- rtylrs/rtylr 1485 (H50 -0.0008, Q50 -0.001): `chi` leaves dozens of packages. They import the HTTP server package of the tree in its place, which brings several libraries at two steps.

## E3, the other falls with H25

- **The wrapper comes and nobody moves to it, or it wraps something new**: 0xmanhnv/corvid 72, Blocktunium/gonyx 13, VrncQuentin/harness 80, YawDev/todo-web-api 36, trustwallet/go-libs 85, eshu-hq/eshu-collector-kubernetes-live 5 (-0.128, the largest),
  OpenNSW/nsw-srilanka 560, altalune-id/template 3, gardener/docforge 186 (a mock comes with it), raralabs/pm5-emulator 12.
- **An old package takes the library in**: alexfalkowski/go-service 2495 (`negroni` goes from `transport/http` to `net/http`, which 25 packages import and not 3), choria-io/ccm 28, ivorscott/saas-core 21, krobus00/IoT-BE 12, trufnetwork/kwil-db 225,
  xy-planning-network/trails 105.
- **No outside import changes at all, and an inner one does**: lhns/remote-docker 48 ("Take Docker out of the packages that do not need it", -0.010), distroy/ldgo 6, kivutar/goro 19 (`glog` there is a package of the project itself; I took the title for the library).
  In lhns a package of notices was freed from the package for Docker by turning the import round. The Docker package is clean by itself and now reaches a library at two steps.

With Q the falls are APIKiller, gonyx, workflow, go-service, go-util, ldgo, docforge, saas-core, goro, IoT-BE, remote-docker, mogenius-operator 227, kwil-db, raphael-foliveira/chi-gorm 21, and rtylr with Q50.

E3, stayed with all four, 10: EBWi11/AgentSmith-HUB 17, TheCaptiansLedger/purser 361, hop-top/aps 81, kcp-dev/kcp 2842, panyam/agni 2358, peiman/ckeletin-go 268, pion/webrtc 3652, pokt-network/pocket 838, vegaprotocol/vega 3740: no package changes its
imports. kipit-labs/kipitiny 561: the Docker package gets another place.

## B6, fell with H25, 8

- cadence-workflow/cadence-go-client 1308, wabarc/wayback 390: one library for another, and one more package takes the new one. dark-person/ComicInfo-Parser 195: `zerolog` for `logrus`, and two more packages log.
- dvictor357/blockchain-gateway 1: `gin` goes, and three libraries come. k3s-io/kine 179: two libraries for one.
- kubernetes/node-problem-detector 805: the code of `cadvisor` is copied into a package with two libraries. metal-stack/metal-hammer 78: a package is deleted that was better than the mean.
- nhost/cli 667 (-0.064): the command is written again, with seven new packages for one.

carvel-dev/ytt 639 falls with H50 too. 28 stay, 18 of them because one library takes the place of another in the same packages.

**B6, fell with Q25, 29, or Q50, 24.** 22 with Q25 do not fall with H25. Nearly all have done what the title says: `resty` in NorskHelsenett/ror-agent 146 (-0.018), `go-homedir` in carapace-sh/carapace-bin 1172 (-0.016), `govalidator` in zmap/zlint 294 (-0.014),
`log15` in kalbasit/ncps 123, `xerrors` in anacrolix/torrent 600, `uuid` in FoundationDB/fdb-kubernetes-operator 2411, `chi` in ministryofjustice/opg-sirius-lpa-frontend 647, and 15 more. In 36 pull requests the tree has fewer libraries afterwards. Q25 falls in 24 of
them and H25 in 2.

## G

- The hub raises H25 in 8 trees: RoaringBitmap/roaring, charmbracelet/bubbletea (+0.071), cpamp-hq/cpamp, go-webauthn/webauthn, hyperjumptech/grule-rule-engine, prometheus-community/postgres_exporter, cloudflare/cloudflare-go (+0.210), aliyun/alibaba-cloud-sdk-go (+0.260).
- H50 and Q50: roaring, cpamp, cloudflare-go, alibaba-cloud-sdk-go. These have 2 to 5 libraries.
- Q25: the 8 of H25 and heartleo/zlib. In boyter/scc it stays.
- The wrapper does not raise H50 in mozilla-ai/cq (-0.005).

## S5

- tldx `1621d797`, all four rise (H25 +0.015) and it deserves down: libraries come to the packages, and a large clean package comes too.
- tldx `14b184ba`, all four rise (H25 +0.008), deserves down: a package with `mcp-go` and a clean one come.
- govmomi `0f8cf047`, Q25 and Q50 rise: a package begins to import a library that the tree did not have. gpt-load `43b2554f`, Q25 rises for the same.
- scc `4a2b4d3f`, Q25 stays: a new library again.
- httpx `165ae28e`, Q25 and Q50 fall: the runner gives up `gocsv`.

# The scale

One tree for each of 59 repositories, 49 of C6 and 10 of S5. No tree has a value of `boundaries` or `dead_code`.

| | H25 | H50 | Q25 | Q50 |
| --- | --- | --- | --- | --- |
| Lower quartile | 0.359 | 0.325 | 0.599 | 0.533 |
| Median | 0.492 | 0.407 | 0.685 | 0.630 |
| Upper quartile | 0.633 | 0.567 | 0.762 | 0.706 |
| From 0.1 to 0.9 | 97 % | 95 % | 98 % | 98 % |
| Rank correlation with outside libraries | -0.56 | -0.52 | 0.48 | 0.44 |
| with packages | -0.07 | -0.16 | 0.62 | 0.54 |
| with `acyclicity` | -0.13 | -0.15 | -0.06 | -0.10 |
| with `coupling` | 0.03 | 0.00 | 0.38 | 0.38 |
| with `depth` | 0.14 | 0.17 | -0.23 | -0.16 |
| with `fan_out` | -0.11 | -0.09 | -0.62 | -0.57 |
| with `main_sequence` | 0.10 | 0.04 | -0.29 | -0.32 |
| with `modularity` | 0.08 | 0.12 | 0.39 | 0.42 |

H is wide and repeats no part of the score. Q goes *up* with the number of libraries and of packages. That is wish I given up, seen on real trees.

# What speaks against the measure

**1. Q pays for a new library.** It divides by the number of libraries. A library that one package begins to import raises Q25 whenever that package has fewer users than the average library, and that is so for 96 % of the packages in the median tree, and for more than half of them in 54 of 59 trees.
The other way round, a removed library lowers it: `gin` in mogenius-operator 227, `resty` in ror-agent 146. The protocol accepts that a library better than the mean raises `x`. It does not say that nearly every one is.
This is not a flaw of a parameter. The form is wrong for the purpose.

**2. A layer that does nothing is paid.** The distance is counted in packages, so a package that only passes calls on moves everything behind it one step away. I put one before the busiest package with libraries in each real tree. H25 rose in 51 of 57, by 0.014 in the median. A real wrapper for the
most used library gives 0.032, and in 13 of 54 trees the empty layer pays more than the wrapper. ascore's `depth` may charge something for it. A renaming package, as in datarobot-oss/cli 460, is paid too. That objection is from the last run and is not answered.

**3. Alpha is a taste, and it is not what failed.** Nothing in the model gives 1/4 or 1/2. The conditions pull in opposite ways. `objections.py` ran conditions 2 to 5 for 21 values from 0 to 1. The hub needs alpha of about 0.4 or more for H. The isolated pull requests are best at 0.35 or less.
For H the best is 24 of 28 with 35 rises to 23 falls, at any alpha. For Q it is 25 of 28, and B6 never comes to half. **So no alpha meets condition 2 with either form.** What fails is the mean: 18 of the 23 falls of H25 are pull requests in which no package loses
a library, and 9 of its 35 rises are such pull requests too.

**4. The surgery of G is kinder than life.** It takes the library with the most importers, 15.5 in the median tree. In the 28 isolated pull requests the median is 2 packages freed, and in 14 of them it is one. The protocol asks for at least two, so half of the real cases are outside the test. Also the wrapper of G imports one library and
nothing else, and nobody else changes. With every library of every tree put behind a wrapper, H25 rises in 717 of 735 when it has two importers or more, and in 706 of 834, 85 %, when it has one. The real ones rise in 86 %. For Q the wrapper test cannot fail at all, as shown above.

**5. In some trees one package decides.** I took the libraries away from one package and left the rest. In the median tree the heaviest package is worth 0.038, and in 23 of 59 more than 0.05. In bubbletea it is the root (0.222 to 0.532), in alibaba-cloud-sdk-go `sdk/responses` with 302 users (0.495 to 0.650), in murex `lang`
(+0.139), in kubebuilder `pkg/machinery` (+0.134). It is mostly the core or a bag of helpers: `utils` in coroot and olake-go, `pkg/util` in manba. A logger is the heaviest in kwok (+0.058) and huatuo (+0.019). One may call this right for a core. For a logger with one library it says that every package
is a quarter exposed to `logrus`, which no maintainer will repair.

**6. The maintainer is still sent to the wrong place, though less often.** The single import whose loss pays most stands in a package with one library in 43 of 58 trees. In grule-rule-engine it is `x/text` in a benchmark example, in metallb `glog` in a test router, in phoneinfoga `testify` in the mocks.
In heartleo/zlib `internal/cli` has 17 libraries, and dropping any one of them is worth 0.001. The better cases are new and come from the fading: `reflect2` in alibaba-cloud-sdk-go, `cbor` in webauthn, `pretty` in govmomi, each in a package that many use.

**7. An inner import now moves the number, and not always the way it deserves.** In lhns/remote-docker 48 and kivutar/goro 19 no import of a library changes and H25 falls by 0.010. A clean package that begins to reach one library at two steps loses 0.2 with H25. A package with six libraries that gets a seventh
pays 0.018. So the first distant touch costs ten times more than the seventh real import.

**8. Examples and tools still count.** scc has 0.514, and 0.125 without its scripts and examples. ent goes from 0.849 to 0.707. All others move by 0.05 or less. This is weaker than in the last run.

Known, named by the protocol or found in an earlier run: the cut into packages, copied code, a library that brings twenty others, a split of a module, new packages better than the mean, a program and a library judged alike.

# Verdict

The hypothesis falls. The model is sound where it is stated: the matrix is monotone, the hub is answered for trees with many libraries, documentation moves nothing, and a removed library lifts H five times for each fall. H50 is one condition short. But that condition is the one about isolation, and it is
not near: 31 rises to 27 falls, and 20 of 28 where a package did let go of a library. H25 does better there, 24 of 28, which is what direct imports alone gave, and then it lets the hub through. Q does better on E3 because it is paid for the new library that the wrapper brings, and for the same reason it punishes the removal of one.
The failure is again that of a mean over packages: the new package joins the mean, and what it does to `x` is of the same size as what it frees.
