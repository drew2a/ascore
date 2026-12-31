# How the protocol was read, and how the new lists were collected

## How the protocol was read where it is silent

Written on 30 December 2026, before anything was measured with `direct.py`.

- Files, modules and libraries are read as `../isolation/isolation.py` reads them. A file with no `go.mod` above it is
  left out, so a tree without any `go.mod` has no value and leaves the denominators.
- A package is a directory with at least one counted file. `s(p)` for F is the number of those files.
- `x` stays the same when it moves by no more than 1e-12. It rises or falls when it moves by more.
- Every share is a share of all compared pull requests of the set, those that stay included.
- "At least twice as often as it falls" is met when the rises are at least 2 times the falls, and "three times" likewise.
- Stage 1 stops the check when each of the four candidates breaks at least one of the two limits: E rises in fewer than
  half, or falls in more than one of five.
- Condition 4 and 5 compare the packages, by directory, that are in both trees. A commit goes to condition 5 when one of
  them has another **number** `d`. A library that takes the place of another in the same package leaves `d` as it was.
- Condition 4, first part: no `d` changes and the packages are the same. `x` must stay by the limit of 1e-12, for F too,
  where one more file in a package is a move. Second part: no `d` changes and packages come or go.
- A package that moves to another directory goes and comes.
- Condition 5: **up** when packages that were there stop importing libraries, **down** when they begin to, **neither**
  when the commit does both in like measure or only renames. New and deleted packages are taken into account by what the
  commit did as a whole. Up and down are right when `x` moves that way by more than 1e-12, neither is right when `x`
  moves by no more than 0.01.
- Condition 6 takes the tree after the pull request in C5 and the newest commit in S4. The limits 0.1 and 0.9 are
  inside. The rank correlation is that of Spearman with mean ranks for ties. A tree for which ascore gives no value of a
  sub-metric is left out of that correlation. "Weaker" is about the size, without the sign.

## The lists

The four lists and the rest of this file were written on 30 December 2026, before anything in E2, B5, C5 or S4 was measured, with
one exception that is told under S4. Every query was run as `gh search prs "<query>" --language Go --merged --match title
--limit 200 --json repository,number,title`. No repository of an earlier list was taken: every `list*.tsv` in the folder
above and its subfolders, `../../go/listA.tsv` and `../../go/listC.tsv`, 1112 repositories. None of S4 was taken for the other
three, and at most two pull requests are from one repository over those three together. The columns are the set, the repository,
the number, the title, the commit before and the commit after. Three rows have no commits: `measure.py` finds none, and
`skipped.tsv` says why. Nothing is added after the measurement.

## Set E2

The honest titles of the queries of set E were used up by the last run. So new queries were made from six patterns, "decouple X",
"abstract X", "isolate X", "hide X", "X behind" and "wrap X client", with these 111 names for X:

mongo, mysql, postgres, s3, gcs, azure, nats, rabbitmq, amqp, elasticsearch, etcd, consul, vault, badger, bolt,
leveldb, rocksdb, sqlite, fiber, chi, mux, fasthttp, websocket, resty, slack, discord, telegram, stripe, openai,
anthropic, langchain, go-git, github, gitlab, terraform, packer, containerd, podman, buildkit, sarama, jwt, zerolog,
slog, sentry, datadog, statsd, jaeger, opentracing, otel, uuid, yaml, toml, ebiten, sdl, glfw, tview, tcell, lipgloss,
bubbletea, survey, cobra, pflag, viper, cron, temporal, btcd, geth, solana, ipfs, libp2p, cometbft, tendermint, wasm,
wazero, starlark, cel, casbin, ldap, ent, gorm, sqlx, pgx, xorm, bun, firestore, spanner, bigquery, pubsub, sqs,
dynamodb, gocql, clickhouse, mqtt, docker, kubernetes, client-go, controller-runtime, helm, redis, kafka, prometheus,
opentelemetry, grpc, protobuf, aws, logrus, zap, gin, echo, lru, testify.

And these 41:

"decouple third-party", "decouple external library", "decouple vendor", "wrap external dependency", "third-party
behind interface", "third party library behind", "library wrapper package", "own wrapper around", "confine", "confine
to package", "quarantine dependency", "restrict usage of package", "only import in", "single package imports", "move
to its own package client", "extract adapter package", "extract client into package interface", "port and adapter
sdk", "anti-corruption", "leaking sdk types", "leak library types", "leaks types", "remove sdk types from", "remove
types from public api dependency", "drop types from api third-party", "replace concrete client with interface",
"logging facade", "logger abstraction", "logging abstraction", "storage abstraction", "database abstraction",
"introduce abstraction layer", "vendor-neutral", "library agnostic", "framework agnostic", "sdk agnostic", "provider
interface sdk", "remove from domain layer", "domain layer dependency", "core free of", "free of dependency".

With the answers to the queries of set E they gave 2361 titles outside the old repositories. The word filter of set E, with a few words
more, kept 1484, and 1413 with at most two from one repository. Of these 729 had been read and passed over or used in the last run, and 684 were new.
All 684 were read, and 60 more that the filter had cut for a word such as "test" or "fix". 100 were chosen: the title names a third-party library, or a
service or a database that is reached through one, and says that it is isolated, wrapped, hidden, moved to a package of its
own, or that code is decoupled from it. **So the set has no honest titles left in what the queries gave.** Among the titles in old
repositories 419 passed the filter. They were not read.

The set is looser than E. In E most titles name a library. Here many name a service: GitHub, AWS, Slack, Discord. The code may reach
it without a library. Such titles were kept, because the title alone does not tell.

Left out by title: files and command line flags that are hidden, isolation of processes, accounts, tests or infrastructure, "vendor-neutral" formats, an
abstraction that names nothing ("storage abstraction", "logging abstraction"), parts of the project itself.

## Set B5

The pool is that of set B4, the same titles in the same random order (`../isolation/queries.md`). Titles 1 to 110 were read for
B4. Titles 111 to 242 were read now, without those of repositories that are in a list by now, and 90 were chosen by the rule of B4. The other 1944 titles were not read.

## Set C5

The titles of set C3 in their random order (seed 3), as for C4. The repositories of the old lists and of S4 were taken out, which left
3911. In that order the first 55 repositories with at least 1000 stars were taken, one pull request from each. The words that
choose a title are "docs", "documentation", "readme", "contributing", "typo" and "godoc". So a few change code as well, by their
titles dagucloud/dagu 5816, kenn-io/agentsview 4013 and ogen-go/ogen 1690. They were chosen by the same rule and stay.

## Set S4

The search of set S3 with another seed (5): 55 libraries and 323 programs outside the old repositories. The first five of each that are
what the group says by their own description, and have at least 20 Go files and a `go.mod`, were taken. The commits are the last 30
without merges on the default branch. The columns are those of `listS3.tsv`.

Libraries: dropbox/goebpf, wagslane/go-rabbitmq, urfave/cli, royalrick/weapp, xormplus/xorm.
Programs: Paca-AI/paca, aquaproj/aqua, DEEIX-AI/DEEIX-Chat, juggleim/im-server, geekjourneyx/md2wechat-skill.

Passed over for fewer than 20 Go files: allegro/bigcache, schollz/progressbar, DimitarPetrov/stegify, bcicen/slackcat. ying32/govcl has no `go.mod`,
and majd/ipatool is a program.

**The exception.** arl/statsviz stood in the place of xormplus/xorm at first. Its 33 files were counted with those in `_examples`, which the measure
leaves out, and it has 18 without them. This was seen when S4 was scanned, from the number of files. No value of `x` of any tree had been seen then. The next library in the order took its place.

**A mistake that was seen after the measurement.** xormplus/xorm has no `go.mod` of its own, only one under `vendor`, and I took that for its own.
So it has no value, and S4 has nine repositories. It stays in the list, because nothing is added after the measurement. The next one in the
order is wechatpay-apiv3/wechatpay-go. Its last 30 commits were scanned aside: none moves any candidate. It would add 30 quiet
commits to condition 4 and change no answer.

S4 was scanned before E2 was complete, in order to write `deserved.tsv`. The script printed which packages change `d` and which
come or go, and no value of `x`.
