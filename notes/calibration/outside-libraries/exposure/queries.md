# How the new lists were collected, and how the protocol was read

This file and the four lists were written on 30 December 2026, before anything in A3, B3, C3 or S2 was measured. The old
sets had been measured by then.

Every query was run as `gh search prs "<query>" --language Go --merged --match title --limit 200 --json
repository,number,title`. No repository of `../listA.tsv`, `../listB.tsv`, `../../go/listA.tsv`, `../../go/listC.tsv`,
`../excess/listA2.tsv`, `../excess/listB2.tsv`, `../excess/listC2.tsv` or `../excess/listS.tsv` was taken, none of set S2
was taken for the other three, and at most two pull requests are from one repository over the three lists together. The
lists are longer than the 40 that are aimed at, because many small repositories are skipped. Nothing was added after the
measurement.

## Set A3

Queries: "into separate go module", "into separate module", "into a new module", "into a new go module", "into
nested module", "into submodule", "into sub-module", "into own module", "into standalone module", "into dedicated
module", "into subpackage module", "as separate module", "as separate go module", "as own module", "as a nested
module", "as standalone module", "as submodule go", "make its own module", "its own go module", "own go modules",
"separate go modules", "different module", "different modules", "subdirectory module", "turn into module", "convert
to module", "convert into module", "split up module", "split repository modules", "split the module", "splitting
module", "module split", "separating module", "decompose module", "detach module", "unbundle module", "separate
go.mod files", "separate go mod", "own go.mod file", "have own go.mod", "dedicated go.mod", "nested go.mod", "second
go.mod", "additional go.mod", "go.mod files", "go.mod file for", "create go.mod", "new go.mod", "move go.mod",
"split go mod", "go mod split", "move to own go module", "move to separate go module", "move to new module", "move
to go module", "move to nested module", "move to submodule", "move to sub-module", "move tests module", "move
integration tests module", "move e2e module", "move example module", "move examples module", "move tools module",
"move tools go.mod", "move provider module", "move plugin module", "move driver module", "move adapter module",
"move adapters modules", "move client module", "move sdk module", "move cli module", "move cmd module", "move server
module", "move types module", "move proto module", "move apis module", "move store module", "move benchmark module",
"move contrib module", "move otel module", "move generator module", "move core module", "move common module", "move
testutil module", "move test helpers module", "extract api module", "extract client module", "extract sdk module",
"extract core module", "extract types module", "extract driver module", "extract plugin module", "extract cli
module", "extract proto module", "extract submodule", "extract submodules", "extract go modules", "extract modules",
"separate module tests", "separate module e2e", "separate module benchmark", "separate module tools", "separate
module cli", "separate module client", "separate module plugin", "separate module otel", "separate module provider",
"separate module cmd", "separate module docs", "module boundary", "module boundaries", "leaf module", "root module
dependencies", "root module", "core module dependencies", "opt-in module", "optional module", "optional dependencies
module", "heavy dependencies module", "heavy dependency module", "keep dependencies out module", "dependency-free
module", "zero dependency module", "without dependencies module", "reduce module dependencies", "slim module",
"minimize dependencies module", "fewer dependencies module", "dependency isolation", "dependency footprint",
"workspace modules", "go.work module", "multi-module layout", "multi-module repository", "multi-module workspace",
"monorepo modules", "monorepo go modules", "modularise", "modularization", "per-module go.mod", "module per",
"module-per", "importable module", "publish module separate", "versioned separately module", "release separately
module", "independently versioned module", "submodule per", "submodules for", "go submodules", "go sub-modules",
"examples own module", "example own module", "examples own go.mod", "example go.mod", "tests own go.mod", "tests
go.mod", "e2e go.mod", "tools go.mod", "docs go.mod", "cmd go.mod", "sdk go.mod", "client go.mod", "cli go.mod",
"plugin go.mod".

The queries gave 3476 titles outside the old repositories. A word filter kept 1653: a word such as "own", "split" or
"move" beside "module" or "go.mod", and no word that points to other languages, releases or updates. They were put in
random order with a fixed seed (3), at most two from one repository, which left 1544. A second word filter kept 890. The
first 400 of them were read and 142 were chosen: the title says that code moves to a module of its own, or that a module is
split. Left out by title: a new module that nothing is said to move to, a module that is merged back, a `go.mod` that only
changes its place, git submodules, web pages. A title that says only "separate module" may mean something other than a Go
module. Such a pull request stays in the list, because the choice is by title. The set did not come short: 490 titles that
passed both filters were not read.

`gomod.tsv` has the number of `go.mod` files before and after. It was written by `measure.py` with the step `gomod`, from
the lists of files in git and before any candidate was computed for this set. Condition 2 looks at the 114 pull requests
with more of them after.

## Set B3

Queries: "remove dependency", "drop dependency", "replace dependency", "remove library", "replace library", "drop
library", "replace unmaintained", "replace deprecated library", "replace abandoned library", "replace archived
library", "remove unused dependency", "remove heavy dependency", "remove direct dependency on", "remove dependencies
stdlib", "remove dependency on golang.org/x", "remove golang.org/x", "remove x/exp", "remove x/net", "remove
x/sync", "remove errgroup", "remove x/crypto", "remove go-cmp", "remove ginkgo gomega", "remove cobra", "remove
viper", "replace viper with koanf", "remove pflag", "remove kingpin", "remove go-flags", "replace urfave/cli with
cobra", "replace cobra", "remove docopt", "remove logr", "remove zap", "replace zap with zerolog", "replace zerolog
with slog", "replace logrus with zap", "replace logrus with zerolog", "replace glog with", "replace klog with",
"migrate from logrus", "migrate to slog", "switch to slog", "use log/slog", "replace log15", "remove go-kit",
"replace go-kit log", "remove gokit", "remove echo framework", "replace gin with", "replace chi with", "replace echo
with", "replace httprouter", "replace fasthttp", "remove resty", "replace resty", "replace gorilla/websocket with",
"replace nhooyr websocket", "remove gorilla", "remove negroni", "remove alice", "remove samber", "remove lodash lo
slices", "replace lo with slices", "remove go-funk", "remove set library", "remove golang-set", "remove mergo",
"remove copystructure", "remove deepcopy library", "remove structs library", "remove go-homedir dependency", "remove
homedir", "remove go-isatty", "remove fatih/color", "replace fatih/color", "remove tablewriter", "remove survey",
"replace survey", "remove promptui", "remove progressbar", "remove color library", "remove go-humanize", "remove
units library", "remove docker/go-units", "remove uuid dependency", "replace satori", "replace gofrs uuid", "replace
google/uuid", "remove ulid", "remove xid", "remove shortid", "remove go-yaml", "replace gopkg.in/yaml", "replace
yaml.v2 with", "replace yaml.v3 with", "migrate from gopkg.in/yaml.v3", "use goccy/go-yaml", "remove toml library",
"replace BurntSushi toml", "remove hcl dependency", "remove easyjson", "remove ffjson", "replace jsoniter with",
"remove gjson", "remove sjson", "remove jsonparser", "remove msgpack", "remove validator dependency", "remove
govalidator", "remove go-playground validator", "remove envconfig", "replace envconfig", "remove godotenv", "remove
env library", "remove boltdb", "replace boltdb with bbolt", "replace lib/pq with pgx", "remove lib/pq", "migrate
from lib/pq to pgx", "remove gorm", "replace gorm", "remove sqlx", "remove squirrel", "remove ent dependency",
"replace go-sqlite3 with modernc", "remove go-sqlite3", "replace mattn sqlite", "remove badger", "replace redigo
with go-redis", "replace go-redis with", "replace sarama with", "replace sarama with franz-go", "remove sarama",
"migrate aws-sdk-go to v2", "aws-sdk-go-v2 migrate", "remove aws-sdk-go", "remove aws sdk v1", "remove azure sdk
dependency", "replace dgrijalva/jwt-go", "replace jwt library", "remove jose dependency", "replace square/go-jose",
"remove hashicorp", "remove go-retryablehttp", "remove go-version", "remove golang-lru", "replace golang-lru",
"remove groupcache", "remove go-cache", "remove ristretto", "replace backoff library", "remove cenkalti backoff",
"remove avast/retry-go", "remove cron library", "replace robfig/cron", "remove opentracing", "replace opentracing
with opentelemetry", "remove opencensus dependency", "remove jaeger client", "remove statsd library", "remove
datadog dependency", "replace golang/protobuf", "remove golang/protobuf", "replace gogo protobuf", "remove
protoreflect", "remove grpc-gateway dependency", "remove grpc dependency", "remove etcd dependency", "remove consul
dependency", "remove kubernetes dependency", "remove k8s.io/kubernetes", "remove client-go dependency", "remove
controller-runtime dependency", "remove helm dependency", "remove docker library", "replace docker client library",
"remove moby dependency", "remove containerd dependency", "remove runc dependency", "remove go-git", "replace
go-git", "remove libgit2", "remove fsnotify", "remove doublestar", "replace gobwas/glob", "remove afero dependency",
"remove go-bindata", "replace go-bindata with embed", "replace packr with embed", "remove packr", "replace statik
with embed", "remove rice embed", "remove pkger", "remove sprig", "replace blackfriday with goldmark", "remove
blackfriday", "replace goquery", "remove bluemonday", "remove xerrors dependency", "remove cockroachdb/errors",
"remove juju/errors", "replace juju errors", "remove emperror", "remove go-errors", "remove multierror", "use
errors.Join", "use stdlib errors", "use standard errors package", "use net/http instead of", "use slices package
instead of", "use maps package instead of", "use math/rand/v2 instead", "use crypto/rand instead of library", "use
embed instead of", "use testing instead of".

The queries gave 2976 titles outside the old repositories. The titles of each query were put in random order with a fixed
seed (3), and one was read from each query in turn, one from each repository. The first 165 were read and 134 were chosen:
the title says that a third-party library is removed or replaced. Left out by title: titles that name no library, code of
the project itself, tools, pages in other languages, and a library that is removed from tests of one kind or from a
Dockerfile only.

## Set C3

Queries: "docs: update", "docs: fix", "docs: fix link", "docs: mention", "docs: explain", "docs: example", "docs:
rewrite", "docs: note", "docs: update README", "README: add", "README: fix", "README: update", "README badge",
"README link", "README example", "readme improvements", "improve README", "update README.md", "fix typo in README",
"typo in documentation", "typos in docs", "fix typos comments", "documentation: update", "documentation: fix",
"document how to", "document usage", "document flag", "godoc comments", "fix godoc", "CONTRIBUTING fix",
"installation docs", "docs grammar", "docs spelling", "docs broken links", "changelog docs", "add docs for", "remove
outdated docs", "adopters list", "FAQ docs", "tutorial docs".

The titles that name docs, documentation, README, CONTRIBUTING, godoc or a typo, 5306 of them, were put in random order
with a fixed seed (3). Repositories were taken in that order if they have at least 1000 stars, one pull request from each,
until there were 60.

## Set S2

`gh search repos --language go --stars ">=1000" --topic TOPIC`, forks and the old repositories left out. For libraries the
topics `golang-library`, `library`, `go-library` and `sdk` gave 71 repositories, for programs the topics `cli`,
`command-line-tool`, `server` and `self-hosted` gave 351. Each group was put in random order with a fixed seed (3). The
first five that are what the group says, by their own description, and have at least 20 Go files were taken. Only the
numbers of files, of `go.mod` files and of commits were known then. The commits are the last 30 without merges on the
default branch. The four columns of `listS2.tsv` are the set, the repository, the commit and its parent.

Libraries:

- jaypipes/ghw: the README says "`ghw` is a Go library providing hardware inspection and discovery".
- mochi-mqtt/server: "embeddable high-performance Go MQTT v5 server". The README offers it as a library first and as a
  binary second.
- getsentry/sentry-go: "the official Go SDK for Sentry", with `go get`.
- silenceper/wechat: "WeChat SDK for Go", and the README shows the import.
- ajstarks/svgo: "Go language library for SVG generation", with `go get`. It has many example programs beside the library.

Programs:

- t8y2/motty: a desktop application for SSH.
- photoprism/photoprism: a photo server that a user hosts himself.
- dimonomid/nerdlog: a log viewer for the terminal.
- AlexxIT/go2rtc: a streaming application.
- SurgeDM/Surge: a download manager for the terminal.

Passed over because they are of the other kind or neither: qualcomm/GenieX, mudler/edgevpn, operator-framework/operator-sdk,
charmbracelet/bubbles. Passed over for fewer than 20 Go files: guptarohit/asciigraph, alitto/pond, rapidloop/rtop.
Adembc/lazyssh was passed over because it has only 28 commits without merges.

## How the protocol was read where it is silent

- Files, libraries, packages and modules are read by `../excess/excess.py`. A directory with no `go.mod` above it is not a
  package there. So a tree without any `go.mod` has no package and is not measured, and leaves the denominators.
- A `go.mod` counts when `excess.py` reads it: not under `vendor`, `testdata` or a name that starts with a dot or `_`.
- `x` stays when it moves by no more than 1e-12. It rises or falls when it moves by more.
- "At most one of ten" is a share of all compared pull requests of the set, those that stay included.
- Condition 1 allows a largest move of exactly 0.01, and condition 5 asks for less than 0.01.
- Condition 5 is judged for each candidate over the commits in which that candidate moves. The direction a commit deserves is
  written from its diff. **Up**: packages that were there need or carry fewer libraries. **Down**: a library comes to packages
  that were there, or new packages come that need more than the tree had. **Neither**: the commit does nothing to
  who needs or carries which library, for example it cuts a package in two or adds packages out of libraries that are there.
  A move in a commit that deserves neither counts as wrong, whatever its direction.
- Condition 6 takes the tree after the pull request in C3 and the newest commit in S2. The limits 0.1 and 0.9 are inside.
  The rank correlation is that of Spearman, with mean ranks for ties.
- The correlations with the number of packages and with `coupling` are over the same trees. A tree for which ascore gives
  no `coupling` is left out of that one.
