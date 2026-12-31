# How the protocol was read, and how the new lists were collected

## How the protocol was read where it is silent

Written on 30 December 2026, before any candidate was computed on E3, B6, C6 or S5.

- Files, modules and libraries are read as `../isolation/isolation.py` reads them. A file with no `go.mod` above it is left out. A tree
  without any package that is measured has no value, and the pull request goes to `skipped.tsv`.
- `alpha^(dist - 1)` is 1 for a direct import, also when alpha is 0. A path runs through packages of the tree only.
- `x` stays the same when it moves by no more than 1e-12. It rises or falls when it moves by more.
- Every share is a share of all compared pull requests of the set, those that stay included. That holds for the second part of condition 2
  and for set G as well. "At least twice as often" is met when the rises are at least 2 times the falls.
- Condition 2, the second part: a package lost a direct import when a library it imported before is not among those it imports after. The package
  must be in both trees, by directory. "None gained one" is about packages in both trees too. A new package may import what it likes: it is
  the wrapper. The answer for each pull request is in `isolated.tsv`. The step `trees` of `measure.py` writes it and computes no candidate.
- S5: a commit changes an import of an outside library when, in a counted file that it touches, the set of outside libraries is another one after it. New
  and deleted files count, and a renamed file is one deleted and one new. The comparison is with the first parent.
- Condition 5: **up** when, taken as a whole, packages that were there stop importing libraries. **Down** when packages begin to import them, or when
  a new package comes with a library. **Neither** when no package changes its set of libraries, or a library only takes the place of another, or
  both happen in like measure. Up and down are right when `x` moves that way by more than 1e-12, neither is right when `x` moves by no more than 0.01.
  These are the rules of the last run. New packages with a library are the doubtful case, because the protocol accepts that a new package better than the mean raises
  `x`. So `deserved.tsv` marks them, and the numbers without them are given beside.
- Set G: the hub is made in every tree with at least one outside library. The wrapper takes the library with the most direct importers, and of equal ones the
  first by name. A tree in which no library has two importers has no wrapper and leaves the denominator.
- Condition 6 takes the tree after the pull request in C6 and the newest commit in S5. The limits 0.1 and 0.9 are inside. The rank correlation is
  that of Spearman, with mean ranks for ties. A tree without a value of a sub-metric is left out of that correlation. "Weaker" is about the size,
  without the sign.

## The lists

The lists and the rest of this file were written before any candidate was computed on them. No repository of an earlier list was taken: every `list*.tsv` in the folder above and its
subfolders, `../../go/listA.tsv` and `../../go/listC.tsv`, 1362 repositories. None of S5 was taken for the other three, and at most two pull requests are
from one repository over those three together. The columns are the set, the repository, the number, the title, the commit before and the commit after. Nothing is added after the measurement.

## Set E3

Every query was run as `gh search prs "<query>" --language Go --merged --match title --limit 200 --json repository,number,title`. The titles of the earlier queries were
used up, so new patterns were asked. 1191 queries were answered. With `L` for a list of 107 libraries and `N` for one of 86 more:

- `L wrapper`, `L adapter` and `L interface`, and `L out of` for the first part of `L`;
- `wrap L`, `extract L`, `encapsulate L`, `direct L`;
- `wrap N`, `N behind`, `extract N`, and `decouple N` for part of it;
- "keep sqlite out of", "keep out of core", "keep out of the domain", "extract from core", "extract adapter", "extract into its own module", "take out of the", "splitting out of
  core", "own module for", "separate module adapter", "library behind", "move adapters out of", "depguard", "import only in", "wraps library", "sdk out of", "driver out
  of the", "dependency out of core", "client library wrapper".

`L`: mongo, mysql, postgres, sqlite, s3, redis, kafka, nats, rabbitmq, elasticsearch, etcd, vault, badger, bolt, gorm,
sqlx, pgx, ent, bun, xorm, cobra, viper, pflag, logrus, zap, zerolog, slog, klog, glog, logr, gin, echo, fiber, chi,
mux, fasthttp, resty, websocket, grpc, protobuf, docker, containerd, buildkit, kubernetes, client-go, controller-
runtime, helm, prometheus, opentelemetry, otel, opentracing, jaeger, sentry, datadog, statsd, aws, azure, gcs, stripe,
openai, anthropic, go-git, go-github, gitlab, terraform, sarama, jwt, uuid, yaml, toml, ebiten, sdl, tcell, tview,
bubbletea, lipgloss, survey, cron, temporal, btcd, geth, go-ethereum, ipfs, libp2p, cosmos-sdk, cometbft, tendermint,
wasm, wazero, starlark, cel, casbin, ldap, testify, gomock, lru, decimal, mapstructure, validator, afero, fsnotify,
goldmark, blackfriday, gopacket, netlink, ebpf, cgo.

`N`: badgerdb, goleveldb, pebble, duckdb, goose, golang-migrate, memcached, pulsar, nsq, zeromq, gopsutil, excelize,
chromedp, playwright, colly, goquery, graphql, gqlgen, thrift, connect-go, twirp, oapi, swagger, openapi, gorilla,
negroni, httprouter, wire, fx, dig, oauth2, go-redis, redigo, minio, pulumi, nomad, k8s, docker-sdk, moby, cadvisor,
cilium, hclog, hcl, go-plugin, raft, serf, memberlist, quic-go, webrtc, pion, ffmpeg, opencv, tensorflow, onnx, ollama,
langchaingo, mcp-go, genai, gemini, bedrock, tiktoken, templ, promptui, pterm, huh, glamour, chroma, color, kingpin,
urfave, go-flags, envconfig, godotenv, koanf, errgroup, pkg/errors, multierror, cockroachdb, tidb, clickhouse, influxdb,
cassandra, scylla, neo4j, dgraph, bleve.

They gave 3372 titles outside the old repositories. A word filter as in `../direct/queries.md` kept 1905. 23 of them were among the answers of the earlier runs, and 1712 were left with at most two from
one repository. A second filter kept the 642 that say more than "adapter" or "interface": wrap, behind, out of, extract, direct, decouple, hide and the like. All 642 were read and 96 were
chosen. **No honest title is left among the 642.** The other 1070 were not read. They mostly add an adapter or an interface as a feature. A first hundred of the filtered titles, read as a sample, were of that kind.

Chosen: the title names a third-party library and says that it is wrapped, hidden, put behind an interface, moved to a package of its own or kept out of other code. Left out: services
and databases on a network (S3, Kafka, Redis as a server, OpenAI, Kubernetes as a cluster), the standard library (`slog`), wrappers for instrumentation that are offered to others, command line tools and
images that are wrapped by scripts, titles that only add a method to a wrapper that is there. SQLite was kept as a library. A few are doubtful and stay: ivorscott/saas-core 21 and BullionBear/mftiko 559 (NATS),
EBWi11/AgentSmith-HUB 17 (the client of Redis), aws/amazon-ecs-agent 1338 and lhns/remote-docker 48 (Docker).

## Set B6

The pool is that of set B4, the same titles in the same random order (`../isolation/queries.md`). Titles 1 to 242 were read for B4 and B5. Without those of repositories
that are in a list by now, 1921 were left. Titles 243 to 384 were read, 140 of them, and 107 were chosen by the rule of B4. The other 1781 were not read.

## Set C6

The titles of set C3 in their random order (seed 3), as for C4 and C5. Without the repositories of the old lists and of S5, 3839 repositories were left. In that order the first 55 with at least 1000 stars were taken, one pull request from each.

## Set S5

The search of set S3 with another seed (6): 46 libraries and 312 programs outside the old repositories. The first five of each that are what the group says by their own description, and have at least 20 counted Go files and a `go.mod`, were taken.
Libraries: cloudflare/cloudflare-go, wasmerio/wasmer-go, mongodb/mongo-go-driver, vmware/govmomi, aliyun/alibaba-cloud-sdk-go. Programs: tbphp/gpt-load, brandonyoungdev/tldx,
Zen-Labs-Corp/hatamoto, projectdiscovery/httpx, boyter/scc. Passed over for fewer than 20 files: schollz/progressbar, denisbrodbeck/machineid, spf13/cobra, arl/statsviz, santhosh-tekuri/jsonschema. majd/ipatool is a program.

`listS5.tsv` has every commit that was read: the set, the repository, the commit, its parent, and the number of files in which an import of an outside library changes. Only the commits
with such a file, and the newest of each repository, are measured. Four libraries and scc reached 200 commits with fewer than 10 of the kind that is looked for: wasmer-go 1, mongo-go-driver 2, govmomi 2, alibaba-cloud-sdk-go 1, scc 7. So S5 has 63 such commits and not 100.
`deserved.tsv` was written from a list of the imports that each commit changes, by file and by package, and from the titles. No value of any candidate had been computed for these trees then.
