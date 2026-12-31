# Results: exposure to outside libraries, as one number

To measure again, from the repository root:

```sh
git clone https://gitlab.com/gitlab-org/api/client-go.git CLIENT_GO
git clone https://gitlab.com/gitlab-org/cli.git CLI
cargo build --release
cd notes/calibration/outside-libraries/exposure
python3 properties.py
python3 measure.py SCRATCH_DIR CLIENT_GO CLI old
python3 measure.py SCRATCH_DIR CLIENT_GO CLI gomod
python3 measure.py SCRATCH_DIR CLIENT_GO CLI new
python3 conditions.py
```

`SCRATCH_DIR` must exist, and the three paths must be absolute. It needs `gh` logged in and about an hour. Full clones of
the repositories of S and S2 are used if they lie in `SCRATCH_DIR/S/OWNER_NAME`. One tree: `python3 exposure.py DIRECTORY`.

Hypothesis and conditions: `../protocol-exposure.md`. Lists, and how the protocol was read where it is silent:
`queries.md`. Both were written before the new sets were measured. Measured on 30 December 2026. No candidate was changed
or added.

**No candidate meets the six conditions, so the protocol selects none.** All six fail condition 3 and condition 5. Those
that see a split (`w` above 0) also fail condition 6: they follow the number of outside libraries, with rank correlations
from −0.85 to −0.89. Those that do not follow it (`w` = 0) do not see a split and fail conditions 2 and 4.

## The properties

**1. Monotone: holds.** The proof is right. No break in 2000 random trees. It is about the sets as they are read: a
library is named after a `require` line, so a changed `go.mod` can also split one library into two names.

**2. A name changes nothing: holds for the names of packages**, `internal` and `main` too. It does not hold for names that
the reader skips. A file renamed from `a.go` to `a_gen.go` leaves the measure, and so does a directory renamed to
`testdata`, `vendor` or `_a`. The only file of a package renamed so takes the package away, 0.167 to no value.

**3. A new package pulls `x` towards its own value: does not hold as written for `w` above 0.** The proof looks at the
new package only. But its library is now carried by every package of its module. Ten packages need the same five
libraries, and an eleventh joins that needs one new library. With R50 it is better than the mean, 0.222 against 0.167, and
`x` falls to 0.160. In 2000 random trees the property breaks 162 times with R25, 163 with L25, 82 with R50, 85 with L50
and never with R0 and L0. Half of it stays true: a package that is worse than the mean always lowers `x`, and the same
package without its library is never worse.

### Moves that the properties allow and a reader would call wrong

All are in `properties.py`, which prints the six candidates. "Five" is a package that needs five libraries, "clean" one
that needs none. One module, if nothing else is said.

| Move | R0 | R25 | L25 | What is wrong |
| --- | --- | --- | --- | --- |
| Ten empty packages are added beside one five | 0.167 to 0.924 | 0.167 to 0.419 | 0.279 to 0.444 | nobody needs less |
| The same ten in a module of their own | 0.167 to 0.924 | 0.167 to 0.924 | 0.279 to 0.934 | the same, and a split makes it larger |
| One constant of a five is cut off into a package | 0.167 to 0.583 | 0.167 to 0.306 | 0.279 to 0.370 | nobody needs less |
| A clean package beside a five is deleted | 0.583 to 0.167 | 0.306 to 0.167 | 0.370 to 0.279 | dead code goes, the number falls |
| Two fives with the same libraries, beside a clean one, are merged | 0.444 to 0.583 | 0.259 to 0.306 | 0.340 to 0.370 | nobody needs less |
| A five, beside a clean one, is cut in two, both halves need all | 0.583 to 0.444 | 0.306 to 0.259 | 0.370 to 0.340 | nobody needs more |
| A library moves from a light package to a five | 0.333 to 0.571 | 0.234 to 0.271 | 0.322 to 0.347 | heavy gets heavier, the number rises |
| The code of the only library is copied into the tree | 0.500 to 1.000 | 0.500 to 1.000 | 0.500 to 1.000 | the same code, now nobody updates it |
| One of the five is copied in as ten packages | 0.167 to 0.927 | 0.167 to 0.473 | 0.279 to 0.482 | the same, and the copy joins the mean |
| A five imports one library through a new package | 0.167 to 0.333 | 0.167 to 0.250 | 0.279 to 0.333 | the five needs what it needed |
| The five are put behind one outside library | 0.167 to 0.500 | 0.167 to 0.500 | 0.279 to 0.500 | the user gets the five and one more |
| A program with five libraries is deleted beside a clean one | 0.583 to 1.000 | 0.306 to 1.000 | 0.370 to 1.000 | the library is as it was |

With L0 there is one more: two packages with a library each, beside a clean one, are merged, and `x` goes from 0.667 to 0.693.

## The old sets, a first look

| Set | Compared | R0 rose, fell | R25 | R50 | L0 | L25 | L50 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| A | 48 | 10, 8 | 38, 2 | 39, 1 | 9, 9 | 38, 2 | 39, 1 |
| B | 35 | 25, 3 | 27, 1 | 27, 1 | 25, 3 | 27, 1 | 27, 1 |
| C | 40 | 0, 0 | 0, 0 | 0, 0 | 0, 0 | 0, 0 | 0, 0 |
| D | 75 | 0, 0 | 1, 0 | 1, 0 | 0, 0 | 1, 0 | 1, 0 |
| A2 | 99 of 100 | 33, 19 | 69, 10 | 69, 10 | 32, 20 | 69, 10 | 69, 10 |
| B2 | 61 of 63 | 45, 1 | 47, 0 | 47, 0 | 45, 1 | 47, 0 | 47, 0 |
| C2 | 55 of 56 | 0, 0 | 0, 0 | 0, 0 | 0, 0 | 0, 0 | 0, 0 |
| S | 300 | 7, 1 | 7, 1 | 7, 1 | 7, 1 | 7, 1 | 7, 1 |

The named cases go as the protocol asks with all candidates that have `w` above 0. With R25: EdgeSync 23 from 0.226 to
0.300, q15 10 from 0.297 to 0.329, cross 39 from 0.103 to 0.128, `d98c1432` from 0.0942 to 0.0940, cilium/ebpf 116 from 0.361
to 0.538. With R0 and L0 q15 10 falls, 0.577 to 0.562 and 0.612 to 0.594. All rows are in `results-old.csv`.

## The six conditions on the new sets

| Condition | R0 | R25 | R50 | L0 | L25 | L50 |
| --- | --- | --- | --- | --- | --- | --- |
| 1. C3, 47 compared | met, none moved | met, none moved | met, none moved | met, none moved | met, none moved | met, none moved |
| 2. A3, 93 with more `go.mod` files: rose | 28, 30 % | 83, 89 % | 84, 90 % | 28, 30 % | 83, 89 % | 84, 90 % |
| 2. the same: fell | 10, 11 % | 3, 3 % | 2, 2 % | 10, 11 % | 3, 3 % | 2, 2 % |
| 2. | **not met** | met | met | **not met** | met | met |
| 3. B3, 87 compared: rose | 46, 53 % | 49, 56 % | 50, 57 % | 46, 53 % | 49, 56 % | 50, 57 % |
| 3. the same: fell, at most 10 % allowed | 17, 20 % | 16, 18 % | 15, 17 % | 17, 20 % | 16, 18 % | 15, 17 % |
| 3. | **not met** | **not met** | **not met** | **not met** | **not met** | **not met** |
| 4. D, `a0dfb23a` | +0.000 | +0.031 | +0.036 | +0.000 | +0.020 | +0.025 |
| 4. D, the other 74 stay | yes | yes | yes | yes | yes | yes |
| 4. | **not met** | met | met | **not met** | met | met |
| 5. S2, below 0.01, of 271 | 269, 99 % | 267, 99 % | 266, 98 % | 269, 99 % | 268, 99 % | 268, 99 % |
| 5. moved without an outside import, `go.mod` or place | 3 | 3 | 3 | 3 | 3 | 3 |
| 5. moved the way the commit deserves | 10 of 21 | 11 of 22 | 11 of 22 | 10 of 21 | 11 of 22 | 11 of 22 |
| 5. | **not met** | **not met** | **not met** | **not met** | **not met** | **not met** |
| 6. `x` from 0.1 to 0.9, of 57 | 54, 95 % | 26, 46 % | 17, 30 % | 55, 96 % | 56, 98 % | 56, 98 % |
| 6. rank correlation with the number of libraries | −0.41 | −0.85 | −0.86 | −0.40 | −0.86 | −0.89 |
| 6. | met | **not met** | **not met** | met | **not met** | **not met** |

Condition 5 depends on a reading. Eleven of the 22 commits deserve neither direction, and any move counts as wrong there. If
these eleven are left out, every other move goes the right way, 11 of 11 (10 of 10 with R0 and L0). The three commits that
change no outside import, no `go.mod` and no place still break the condition. The result does not hang on it, because
condition 3 fails for all six.

## The sets

| Set | Chosen | Compared | No value before or after | Skipped |
| --- | --- | --- | --- | --- |
| A3 | 142 | 111, of them 93 with more `go.mod` files | 1 | 30 |
| B3 | 134 | 87 | 5 | 42 |
| C3 | 60 | 47 | 8 | 5 |
| S2 | 300 | 271 | 29 | 0 |

A tree has no value when it has no `go.mod`. That is all 29 of S2: ajstarks/svgo got its `go.mod` in the second newest of its 30 commits. The
reasons for the skipped are in `skipped.tsv`, mostly fewer than 20 Go files.

## The cases that go against the expectation

### A3, more `go.mod` files after, fell

- **iden3/go-rapidsnark 15**, all six, R25 0.642 to 0.605. The package `witness` lost both of its engines to packages of
  their own and needs one library, not three. The two new packages need two each and pull the mean down. The user of
  `witness` is better off, and the number falls.
- **phoban01/cask 105**, all six, R25 0.319 to 0.315. The program that got its own module began to import three Kubernetes
  libraries in the same pull request.
- **sortie-ai/sortie 1153**, all but R50 and L50. Three packages of tools moved out and became seven, which carry the same
  five libraries as before.
- With `w` = 0 only, seven more: XenitAB/go-oidc-middleware 110, childofemptiness/monitoring-system 6, ewhauser/gbash 38,
  jaegertracing/jaeger 5509, kubevirt/hyperconverged-cluster-operator 4715, pluralsh/kubernetes-agent 45, uber-go/cff 16. New
  packages, or clean packages that went away, moved the mean. No package that stayed needs more.

### A3, more `go.mod` files after, stayed with every candidate, 7

- The moved packages carry in the new module what they carried: AikidoSec/firewall-go 308, KirillYuzh/Gobellim 13, dagger/dagger 3508,
  dolthub/dolt 176, kubernetes-sigs/e2e-framework 546, nirmata/runtime 215.
- tetratelabs/proxy-wasm-go-sdk 265: there is no outside library, 1.0 on both sides.

With `w` = 0 there are 48 more that stay. That is the split not being seen.

### A3, no more `go.mod` files after, fell with R25

These do not count for condition 2. Packages were added or cut in the same module: nati011/b2b 150, nucleuscloud/neosync 1337,
numaproj/numaplane 400, openshift/hypershift 9726, pipelab-org/pipelock 202. In oapi-codegen 1257 the middleware moved to other
repositories and came back as five libraries. In GameplanePanel/Gameplane 995 five modules went to git submodules, and the
light packages in them no longer raise the mean.

### B3, fell

- **One library came for another in a different size**, or came beside it. CnTeng/todoist-cli 16 (`cobra` with `pflag` for
  `urfave/cli`; R0 and L0 rise), adobe/koperator 413 (two more modules of `franz-go` for one `sarama`; R0 and L0 rise),
  appgate/sdpctl 647 (three charm libraries for `survey`), charmbracelet/wish 311 (three `x/` modules for one),
  evilmartians/lefthook 813 (six modules of `koanf` for `viper`), terraform-linters/tflint-ruleset-aws 667 (one module for
  each AWS service for one `aws-sdk-go`), ys-ll/uniterm 1592 (`redigo` with `sentinel` for `go-redis`).
- **The old library is still used elsewhere**: ChainSafe/gossamer 1928 (`fatih/color` came), decentraland/world 105 (`zerolog` came),
  upper/db 627 (`pgx` came with `pgtype`).
- **Something else was done as well**: flanksource/canary-checker 1005 (12 packages need less, one fixture module needs
  three more and weighs more than they do), journeymidnight/yig 103 (`confluent-kafka-go` came; R0 and L0 rise).
- **A package that was better than the mean was deleted, and nobody needs more**: ramalabeysekera/cognito-user-management 9,
  scionproto/scion 3934 (not with R50 and L50), trisacrypto/envoy 269, uselagoon/lagoon-cli 315. In lagoon-cli the
  deleted package held generated code. R0 falls by 0.051 for it.
- **With `w` = 0 only**: castai/kvisor 468, lewtec/gaderno 71, nspcc-dev/neofs-node 581, openziti/edge 242. In kvisor
  `golang-lru` left, and five packages need another library more.

### B3, stayed, 22 with R25

- One library for one other in the packages that use it, 14: Ethernal-Tech/apex-bridge 12, Sea-Shell/gogear-api 411,
  apache/superset-kubernetes-operator 238, confluentinc/cli 978, hackathon-22-winter-01 26, hiromaily/go-crypto-wallet 52,
  kubebuilder-declarative-pattern 61, letsencrypt/boulder 6598, noxecane/anansi 52, omec-project/amf 538, patrickdevivo/askgit 175,
  quay/clair 2453, ruslano69/tdtp-framework 94, smykla-skalski/klaudiush 80.
- No counted file changed its outside libraries, 8: 0xsoniclabs/sonic 10, elbv2-controller 99, penalty-payment-api 148,
  form3tech-oss/f1 248, hairyhenderson/gomplate 1397, kubernetes/ingress-gce 2297, spidernet-io/spiderpool 1399,
  ted-gould/xTeVe 417.

After the fact, and no reason to call condition 3 met: in the 44 pull requests after which the tree has fewer names of
libraries, R25 rose 42 times and fell once. In the other 43 it rose 7 times and fell 15 times.

### S2, every commit that moved

"Deserves" was written from the diff before the direction was looked at (`deserved.tsv`).

| Commit | What it did | Deserves | R0 | R25 | L25 |
| --- | --- | --- | --- | --- | --- |
| ghw `d5c38ed0` | `product` begins to import a plist library | down | −0.0017 | −0.0012 | −0.0008 |
| ghw `5c7fcf4a` | a new package for TPM, no new library | neither | −0.0016 | −0.0002 | −0.0001 |
| ghw `51adb071` | a new package for DeviceTree, no new library | neither | +0.0044 | +0.0027 | +0.0017 |
| ghw `c15584a5` | a new package for watchdogs, no new library | neither | −0.0016 | −0.0001 | −0.0001 |
| ghw `53d5f8f2` | the program gets its own `go.mod`, 24 packages carry less | up | 0 | +0.0206 | +0.0136 |
| ghw `022b1ebb` | `pkg/errors` leaves | up | +0.0255 | +0.0332 | +0.0218 |
| ghw `61a5336a` | `context` is cut into `internal/config` and `internal/log`, nobody needs less | neither | +0.0059 | +0.0029 | +0.0019 |
| ghw `57b4f515` | `snapshot` begins to import `context`, and with it a library | down | −0.0200 | −0.0037 | −0.0024 |
| ghw `600c188d` | a new package `context` between packages, nobody needs less | neither | +0.0056 | +0.0030 | +0.0019 |
| mochi `b26e03a4` | `asdine/storm` leaves | up | +0.0072 | +0.0269 | +0.0179 |
| mochi `e2cb6888` | `badgerhold` leaves | up | +0.0011 | +0.0099 | +0.0065 |
| mochi `d048e4be` | a hook with a new library, `pebble` | down | −0.0093 | −0.0115 | −0.0076 |
| wechat `8c6cee75` | a new package for meetings, no new library | neither | −0.0006 | −0.0001 | −0.0001 |
| wechat `e9673313` | a new package, no new library | neither | −0.0006 | −0.0001 | −0.0001 |
| wechat `ad48392a` | two new packages, no new library | neither | −0.0012 | −0.0003 | −0.0002 |
| wechat `2bc22dc4` | five new packages, no new library | neither | +0.0066 | +0.0016 | +0.0010 |
| wechat `54f08cbd` | a new package for OCR, no new library | neither | −0.0006 | −0.0001 | −0.0001 |
| photoprism `05e51ba9` | an import inside the tree, 8 packages need three libraries more | down | −0.0004 | −0.0001 | −0.0002 |
| nerdlog `6722e1ef` | a table is copied out of a library, and one more library is imported | down | −0.0029 | −0.0085 | −0.0058 |
| go2rtc `06f82d4e` | two new packages, no new library | neither | −0.0013 | −0.0001 | −0.0000 |
| go2rtc `1c880738` | an import inside the tree, `nut` needs two libraries more | down | −0.0009 | −0.0001 | −0.0001 |
| go2rtc `4346d01b` | an import inside the tree goes, 3 packages need one library less | up | +0.0002 | +0.0001 | +0.0001 |

The last two and `05e51ba9` change no outside import, no `go.mod` and no place. Their direction is right: `needed` follows
the imports of the tree, so the condition contradicts the definition here. In nerdlog the new library was in the build
before, behind another one. By the rule in `queries.md` it still counts as down.

## The scale

One tree for each of 57 repositories, 47 of C3 and 10 of S2. ascore gives no `coupling` for alecthomas/kong, which has one package.

| | R0 | R25 | R50 | L0 | L25 | L50 |
| --- | --- | --- | --- | --- | --- | --- |
| Lower quartile | 0.234 | 0.049 | 0.033 | 0.329 | 0.184 | 0.168 |
| Median | 0.302 | 0.083 | 0.061 | 0.379 | 0.213 | 0.198 |
| Upper quartile | 0.407 | 0.163 | 0.134 | 0.465 | 0.274 | 0.255 |
| From 0.1 to 0.9 | 95 % | 46 % | 30 % | 96 % | 98 % | 98 % |
| Rank correlation with outside libraries | −0.41 | −0.85 | −0.86 | −0.40 | −0.86 | −0.89 |
| with packages | −0.19 | −0.55 | −0.58 | −0.18 | −0.56 | −0.59 |
| with `coupling`, 56 trees | 0.01 | −0.13 | −0.15 | 0.01 | −0.13 | −0.17 |

No candidate repeats `coupling`. L25 and L50 pass the first half of condition 6 because the logarithm lifts everybody above
0.1. Half of the repositories lie between 0.184 and 0.274 with L25, so the scale is a narrow band.

## What speaks against the measure

**1. With `w` above 0 it is the number of libraries again.** 39 of the 57 repositories have one or two modules,
and their packages carry nearly everything. In the median repository the mean of `carried` is 97 % of the number of libraries. R25 gives 0.031
to docker-agent with 90 libraries, 0.035 to photoprism with 77 and 0.034 to vitess with 84. M4 of the last protocol had −0.89. Nothing was won.
Without `carried` the correlation is weak, but then `a0dfb23a` and 70 % of the splits do not raise the number. The weight
trades one failure for the other, and no value of the three passes both.

**2. A library counts one, whatever it brings.** Packages of mochi-mqtt/server were imported from an empty module with
`go get` and `go mod tidy`, Go 1.27, 30 December 2026:

| Imported | Needed, by the measure | Carried | Outside modules in the build | `go list -m all` |
| --- | --- | --- | --- | --- |
| mochi-mqtt/server/v2/packets | 0 | 7 | 0 | 49 |
| mochi-mqtt/server/v2 | 2 | 7 | 2 | 49 |
| mochi-mqtt/server/v2/hooks/storage/bolt | 3 | 7 | 3 | 49 |
| mochi-mqtt/server/v2/hooks/storage/badger | 3 | 7 | 18 | 76 |

The hooks for `bolt` and `badger` have the same exposure. One brings three modules and the other eighteen. So five
libraries behind one wrapper look like one library.

**3. It punishes those who use libraries that did what it praises.** `koanf` and the AWS SDK are published as many small
modules, so that a user takes only what he needs. The measure counts each of them. evilmartians/lefthook 813 replaced `viper` with six
modules of `koanf`, and R25 fell from 0.123 to 0.098. The modules in its build went from 34 to 35, and `go list -m all`
from 129 to 87. In tflint-ruleset-aws 667 the build did grow, from 39 to 71, and there the fall is fair.
The count of module names cannot tell the two apart.

**4. The weight of what is carried and not needed has little ground in what a user gets.** Packages that stayed behind in
splits of A3 were taken with `go get` before and after the split:

| Imported | Carried, before and after | Outside modules in the build | `go list -m all` |
| --- | --- | --- | --- |
| mojatter/s2, the root | 8, 1 | 0, 0 | 81, 23 |
| openziti/sdk-golang/ziti/constants | 23, 20 | 0, 0 | 55, 55 |
| crewjam/saml/logger | 9, 6 | 0, 0 | 34, 32 |
| edgelesssys/ego/eclient | 4, 0 | 0, 0 | 430, 8 |
| open-rails/authkit/migrations/postgres | 14, 11 | 0, 0 | 78, 43 |

In all five the user's `go.mod` names the module and nothing else, before and after. What he gets is the choice of versions, and that is
real: a module that requires `gorilla/websocket` 1.4.0 and then imports `mochi-mqtt/server/v2/packets`, which does not
need it, is raised to 1.5.0. But he pays that only for libraries he uses himself, and `carried` does not follow the size
of the version graph: 4 stands for 430 modules and 23 for 55. A quarter or a half is a taste, not a measurement.

**5. It can be raised with nobody less exposed.** That is not only on paper. Of the 83 rises of R25 in condition 2, in 12 no
package that kept its place needs or carries less. In part of them the packages moved to other directories and do carry
less there. In childofemptiness/monitoring-system 6, jaegertracing/jaeger 5509, johanix/tdns 128 and poyrazK/faas 321 nothing went away: a new package
joined the mean. In ghw `61a5336a` and `600c188d` a package was cut or put in between, and the number rose. A new empty
package is the cheapest way up, and a merge of two heavy packages is the next.

**6. It punishes the right change.** iden3/go-rapidsnark 15 is the pattern of EdgeSync 23 again: the interface is set free
from its engines, and the number falls, because every engine becomes a package that needs something. Deleting a clean
package lowers it too, as in lagoon-cli 315.

**7. A program is judged by a rule that does not fit it.** A program is built whole. Nobody imports one package of lazygit,
so what the package carries and does not need costs nobody anything. lazygit has 94 packages in one module and gets 0.128
with R0 and 0.046 with R25. The whole difference is a cost that no user pays. A `go.mod` for its tools would
raise the number and change nothing for those who run it. In S2 the libraries get 0.21 to 0.66 with R25 and the programs
0.04 to 0.25.

**8. Condition 2 is weaker evidence than it looks.** By property 1 a new `go.mod` over a part of a module can only take away
from `carried`. That 83 of 93 rose tests the arithmetic. It does not test that anybody gained, and objection 4 says that
in the build nobody did.

## Verdict

The hypothesis falls. No candidate meets the six conditions, and none is close: with `w` above 0 three are missed, with
`w` = 0 four. Property 3 is false as written for `w` above 0. It is better than the last measure in one thing: a commit
that takes a library from a package, or gives it one, moved the number the right way in 11 of 11 commits of S2. No
other weight between 0 and 1/2 is likely to help, since the weak correlation and the sight of a split pull against each
other. A change would have to touch what is counted, not how it is weighed.
