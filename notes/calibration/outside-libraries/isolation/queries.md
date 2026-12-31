# How the new lists were collected, and how the protocol was read

This file and the four lists were written on 30 December 2026, before anything in E, B4, C4 or S3 was measured. The old
sets had been measured by then.

Every query was run as `gh search prs "<query>" --language Go --merged --match title --limit 200 --json
repository,number,title`. No repository of an earlier list was taken: `../listA.tsv`, `../listB.tsv`,
`../../go/listA.tsv`, `../../go/listC.tsv`, `../excess/listA2.tsv`, `../excess/listB2.tsv`, `../excess/listC2.tsv`,
`../excess/listS.tsv`, `../exposure/listA3.tsv`, `../exposure/listB3.tsv`, `../exposure/listC3.tsv`,
`../exposure/listS2.tsv`. None of set S3 was taken for the other three, and at most two pull requests are from one
repository over the three lists together. The lists are longer than the 40 that are aimed at, because many small
repositories are skipped. Nothing is added after the measurement.

## Set E

Queries: "decouple from", "decouple core from", "decouple from library", "decouple from sdk", "decouple from client-go",
"decouple from controller-runtime", "decouple from kubernetes", "decouple from docker", "decouple from cobra", "decouple
from viper", "decouple from gin", "decouple from gorm", "decouple from logrus", "decouple from zap", "decouple from
grpc", "decouple from protobuf", "decouple from redis", "decouple from kafka", "decouple from aws", "decouple from
prometheus", "decouple from opentelemetry", "decouple from cosmos-sdk", "decouple from tendermint", "decouple from
ethereum", "decouple from libp2p", "decouple from sqlx", "decouple from pgx", "decouple from helm", "decouple from
echo", "decouple from bubbletea", "decouple logging library", "decouple logger from", "decouple domain from", "decoupled
from dependency", "decoupling from", "behind interface", "behind an interface", "hide behind interface", "put behind
interface", "client behind interface", "sdk behind interface", "library behind interface", "logger behind interface",
"redis behind interface", "docker behind interface", "database behind interface", "metrics behind interface", "hide
dependency behind", "hide library behind", "abstract away", "abstract away library", "abstract away client", "abstract
away sdk", "abstract away logger", "abstract away logrus", "abstract away zap", "abstract away docker", "abstract away
kubernetes", "abstract away redis", "abstract away grpc", "abstract away gin", "abstract library", "abstract logging
library", "abstract logger dependency", "abstract out dependency", "abstract third-party", "abstract third party",
"isolate dependency", "isolate dependencies", "isolate library", "isolate sdk", "isolate third-party", "isolate
kubernetes", "isolate docker", "isolate grpc", "isolate protobuf", "isolate usage of", "isolate use of", "isolate
imports", "encapsulate library", "encapsulate dependency", "encapsulate client", "encapsulate usage of", "encapsulate
sdk", "wrap library", "wrap third-party", "wrap external library", "wrap logrus", "wrap zap", "wrap zerolog", "wrap
docker client", "wrap redis client", "wrap kubernetes client", "wrap viper", "wrap sdk", "wrapper around library",
"wrapper for library", "wrapper around zap", "wrapper around logrus", "wrapper around docker", "add wrapper package
for", "adapter for library", "adapter for logger", "adapter for logrus", "adapter for zap", "adapter for redis",
"adapter for gin", "adapter for docker", "adapter for sdk", "introduce adapter", "move behind adapter", "use adapter
instead of direct", "move out of core", "move out of core dependency", "move out of pkg dependency", "move out of api
package", "move out of root package", "move dependency out of", "move library out of", "move prometheus out of", "move
grpc out of", "move cobra out of", "move kubernetes out of", "move sdk out of", "move logrus out of", "move zap out of",
"remove dependency from package", "remove dependency from core", "remove from core package", "remove from domain",
"remove from api package dependency", "remove import from core", "remove direct dependency on", "remove direct
dependency from", "remove direct usage of", "remove direct use of", "remove direct imports", "remove leaky abstraction",
"do not expose library types", "don't expose types from", "do not leak types", "stop leaking", "avoid leaking types",
"avoid importing in core", "avoid import of client-go", "avoid importing", "avoid dependency on package", "no longer
depend on", "make independent of", "make agnostic library", "logger agnostic", "logger interface instead of logrus",
"logger interface instead of zap", "use logger interface", "use interface instead of concrete client", "interface
instead of", "generic logger interface", "own logger interface", "own interface for client", "pluggable logger",
"pluggable library", "make optional dependency", "dependency inversion", "ports and adapters", "hexagonal architecture
adapter", "clean architecture infrastructure", "separate dependency from core", "reduce coupling to", "reduce dependency
on", "break dependency on", "eliminate dependency on package", "limit usage of to package", "centralize usage of
library", "internal wrapper", "facade for", "use facade", "anti-corruption layer".

The queries gave 1417 titles outside the old repositories. A word filter kept 870: a word such as "decouple", "behind",
"wrap", "abstract", "isolate", "interface" or "avoid", and no word that points to backports, fixes, version updates,
documentation or tests. They were put in random order with a fixed seed (5), at most two from one repository, which left
841. All 841 were read and 76 were chosen: the title names a third-party library or an outside dependency, and says that
it is isolated, wrapped, hidden, moved out of a package, or that the code is decoupled from it. So this set has no
honest titles left in what the queries gave.

Left out by title: titles that name no library ("ports and adapters", "pluggable logger"); titles about code of the
project itself, tools and services that are not Go libraries; an adapter that is added for others to use; an interface
that the library itself offers. Also left out, about 25 of them: "remove direct dependency on" a library. Such a title
says that the library goes, which is what set B4 is about. canonical/lxd 16367 was left out because two others of that
repository are in B4 and C4. A few chosen titles are doubtful, and they stay: minio/m3 313 and ZJU-SEL/capstan 16 may
mean Prometheus as a service, VKCOM/statshouse 1754 says "dependencies" and no name.

## Set B4

The queries are those of set B3 in `../exposure/queries.md`, and the answers of the search are the same files. They gave
2690 titles outside the old repositories. The titles of each query were put in random order with a fixed seed (4), and
one was read from each query in turn, one from each repository, 2209 in all. The first 110 were read and 84 were chosen:
the title says that a third-party library is removed or replaced. Left out by title: titles that name no library, tools
and workflows, pages in other languages, a version that is unpinned, and a library that is removed from tests only. 2099
titles were not read.

## Set C4

The queries are those of set C3 in `../exposure/queries.md`, and the titles are in the same random order (seed 3). The
repositories of the old lists and of S3 were taken out, which left 3992. Repositories were taken in that order if they
have at least 1000 stars, one pull request from each, until there were 55. Some titles name a fix of code beside the
documentation (sw33tLie/bbscope 86). They were chosen by the same rule and stay.

## Set S3

`gh search repos --language go --stars ">=1000" --topic TOPIC`, forks and the old repositories left out. For libraries
the topics `golang-library`, `library`, `go-library` and `sdk` gave 63 repositories, for programs the topics `cli`,
`command-line-tool`, `server` and `self-hosted` gave 339. Each group was put in random order with a fixed seed (4). The
first five that are what the group says, by their own description, and have at least 20 Go files and a `go.mod` were
taken. Only the numbers of files, of `go.mod` files and of commits were known then. The commits are the last 30 without
merges on the default branch. The four columns of `listS3.tsv` are the set, the repository, the commit and its parent.

Libraries:

- go-resty/resty: "Simple HTTP, REST, and SSE client library for Go".
- duke-git/lancet: "a comprehensive, efficient, and reusable util function library of Go".
- suyashkumar/dicom: "High Performance DICOM Medical Image Parser in Go".
- ory/fosite: "Extensible security first OAuth 2.0 and OpenID Connect SDK for Go".
- goccy/go-yaml: "YAML support for the Go language".

Programs:

- rasonyang/ai-native-callcenter: a call center that a user hosts himself.
- marvinvr/docktail: Tailscale services for Docker containers, by labels.
- marcosnils/bin: a manager of binaries for the command line.
- root-gg/plik: a file upload server with a web page.
- djylb/nps: a proxy and tunnel server with a web page.

Passed over because they are of the other kind or neither: operator-framework/operator-sdk, kudobuilder/kudo,
manifoldco/promptui. Passed over for fewer than 20 Go files: grafov/m3u8, patrickmn/go-cache, sevlyar/go-daemon,
guptarohit/asciigraph, pemistahl/lingua-go. h2non/gentleman was passed over because it has no `go.mod`.

## How the protocol was read where it is silent

- Files are read by the rules of `../protocol.md`. That includes the rule that a file with no `go.mod` above it is left
  out: without a module path the imports of the project itself look like imports of a library. The new protocol also
  says that `go.mod` is used for the names of libraries and nothing else. The two do not fit together, and this is the
  reading taken. The module path in `go.mod` is used as before to tell the project's own packages from outside ones.
- A tree without any `go.mod` therefore has no value and leaves the denominators.
- Lines are the line ends in a file, and one more when the last line has none. Files are those that are counted, so
  tests and files with a generated name add no lines. A file that says "Code generated" in its text and not in its name
  is counted.
- A library is outside when no module of the tree owns the import path. A module of the same repository that is not in
  the tree counts as a library, named after the repository.
- On the other hosts the `require` lines are those of the importing file's own `go.mod`.
- `x` stays the same when it moves by no more than 1e-12. It rises or falls when it moves by more. So a comment of one
  line is a move. The numbers above 0.001 are given beside, for the reader and not for the verdict.
- "At most one of ten" is a share of all compared pull requests of the set, those that stay included.
- Condition 4 and 5 are divided by the sets `needed(p)` themselves, for directories that are packages in both trees. A
  new name for the same library is a change. A commit that only adds or deletes packages goes to condition 4.
- Condition 5: **up** when packages that were there stand clear of a library they needed, **down** when a library comes
  to packages that were there, **neither** when the commit does both or only renames. A commit that deserves up or down
  is right when `x` moves that way by more than 1e-12. A commit that deserves neither is right when `x` moves by no more
  than 0.01.
- Condition 6 takes the tree after the pull request in C4 and the newest commit in S3. The limits 0.1 and 0.9 are
  inside. The rank correlation is that of Spearman, with mean ranks for ties. A tree for which ascore gives no value of
  a sub-metric is left out of that correlation.
