# How the new lists were collected, and how the protocol was read

This file and the four lists were written on 30 December 2026, before anything in A2, B2, C2 or S was measured. The old
sets A, B, C and D had been measured by then.

Every query was run as `gh search prs "<query>" --language Go --merged --match title --limit 200 --json
repository,number,title`. The search wants every word of a query in the title, so long queries found little. No
repository of `../listA.tsv`, `../listB.tsv` or `../../go/listC.tsv` was taken, and at most two pull requests from one
repository over the three new lists together. The lists are longer than the 40 that are aimed at, because small
repositories are skipped and many trees are not measured. Nothing was added after the measurement.

## Set A2

Queries: "move into its own module", "give its own go.mod", "with its own go.mod", "its own go.mod", "make a separate
module", "make it a separate go module", "make a nested module", "break out into module", "split out module", "split
out go module", "split into multiple modules", "split into multiple go modules", "split repo into modules", "split
into submodules go", "carve out module", "spin out go module", "put in separate module", "separate module for",
"separate go module for", "separate go.mod for", "create go module for", "create separate module", "introduce go
module for", "new go module for", "turn into go module", "convert to separate module", "promote to go module",
"extract into module", "extract to separate module", "extract into separate go.mod", "factor out module", "isolate go
module", "isolate in own module", "move examples to separate module", "move tools to separate module", "move cmd to
separate module", "move e2e tests to separate module", "move api to separate module", "separate api module", "api go
module", "api own module", "client own module", "sdk own go module", "cli separate module", "plugins separate
modules", "avoid pulling dependencies module", "avoid transitive dependencies module", "lighter dependencies module",
"decouple module dependencies go.mod", "multiple go modules", "multi module repo", "go.work split modules", "go
workspace modules", "individual go modules", "sub-module go.mod", "submodule go.mod", "make submodule go", "benchmarks
separate module", "integration tests own module", "own module", "separate module", "separate modules", "separate mod",
"own mod", "nested modules", "nested mod", "sub-module", "sub module", "submodule", "submodules", "extract module",
"extract package module", "split modules", "split out", "split mod", "break module", "distinct module", "discrete
module", "individual modules", "independent module", "multiple modules", "multi-module", "multimodule", "modularize",
"new module", "go.mod for", "add go.mod", "go.mod per", "go.mod examples", "go.mod tools", "go.mod api", "go.mod
dependencies", "module dependencies", "module examples", "module tools", "module api", "module client", "module sdk",
"module cli", "module e2e", "move to module", "isolate module", "isolate dependencies", "decouple module", "standalone
module", "dedicated module", "go.work", "go workspace".

The queries gave 4729 titles outside the old repositories. A word filter kept 1369: a word such as "separate", "split",
"own" or "nested" beside "module" or "go.mod", and no word that points to git submodules, other languages or releases.
They were put in random order with a fixed seed (2), at most two from one repository. The first 330 were read. Of the
next 290 those were read that also passed a second, narrower word filter. 129 were chosen: the title says that code
moves to a Go module of its own, or that a module is split. Titles such as "a new adapter as a nested module" were left
out, because they add code and move none. A title that says only "separate module" may mean something other than a Go
module. Such a pull request stays in the list, because the choice is by title.

## Set B2

Queries: "remove github.com/pkg/errors", "stop using pkg/errors", "get rid of pkg/errors", "migrate from pkg/errors",
"remove multierr", "remove hashicorp/go-multierror", "replace multierror with errors.Join", "use errors.Join instead
of", "remove go.uber.org/atomic", "replace uber atomic with sync/atomic", "remove zap dependency", "remove zerolog",
"remove glog", "remove klog dependency", "replace logrus", "remove sirupsen/logrus", "use slog instead of", "remove
golang.org/x/exp", "drop golang.org/x/exp", "drop x/exp", "remove golang.org/x/net/context", "remove
golang.org/x/xerrors", "remove xerrors", "replace xerrors with", "remove gorilla/websocket", "replace gorilla/mux",
"remove chi dependency", "remove gin dependency", "remove afero", "remove spf13", "remove urfave/cli", "remove lo
dependency", "remove google/uuid", "remove satori uuid", "remove mapstructure", "remove go-spew", "remove color
dependency", "remove aws-sdk-go dependency", "remove jwt-go", "remove ghodss/yaml", "replace yaml library", "remove
json-iterator", "remove jsoniter", "replace json-iterator with encoding/json", "remove gogo/protobuf", "remove
prometheus dependency", "remove opencensus", "remove docker dependency", "remove k8s.io dependency", "remove pointer
library", "remove unnecessary dependency", "remove dependency in favor of stdlib", "in favor of standard library", "in
favor of stdlib", "replace third-party with stdlib", "remove third party library", "remove external library", "remove
deprecated dependency", "remove archived dependency", "eliminate dependency on", "remove semver dependency", "remove
backoff dependency", "remove cast dependency", "remove testify".

The queries gave 1037 titles outside the old repositories, and a word filter kept 1024. The titles of each query were
put in random order with a fixed seed (2). One was read from each query in turn, until 110 were chosen out of 137. The
title must say that a third-party library is removed or replaced. Unlike in the first run, a library that is replaced
by another one counts, because the protocol says "removed or replaced". Left out by title: titles that name no library
and no replacement, code of the project itself, products and tools (Docker, Prometheus as a service), and backports.

## Set C2

Queries: "docs: add", "docs: improve", "docs: clarify", "docs: typo", "README typo", "fix README", "update docs", "add
documentation", "documentation fixes", "fix broken link docs", "docs: correct", "docs: remove", "clarify
documentation", "update CONTRIBUTING", "docs: document".

The titles that name docs, documentation, README or CONTRIBUTING, 2653 of them, were put in random order with a fixed
seed (2). Repositories were taken in that order if they have at least 1000 stars, one pull request from each, until
there were 60.

## Set S

`gh search repos --language go --stars ">=1000" --topic TOPIC` for the topics `golang-library`, `library` and
`go-library`, forks and the old repositories left out: 62 repositories. They were put in random order with a fixed seed
(1). The first five with one `go.mod` and the first five with more were taken, if they have at least 20 Go files. Only
the numbers of files and of `go.mod` files were known then. The commits are the last 30 without merges on the default
branch. The four columns of `listS.tsv` are the set, the repository, the commit and its parent.

One module:

- wneessen/go-mail: "easy to use, yet comprehensive library for sending mails with Go".
- zitadel/oidc: the README lists "the most important packages of the library" for clients and servers.
- pterm/pterm: the README says `go get github.com/pterm/pterm` and shows the import.
- faiface/pixel: "a hand-crafted 2D game library in Go", with `go get`. It is archived, and its commits are old.
- gookit/goutil: helper functions for Go, with `go get` and the import.

More than one module:

- MontFerret/ferret: "embeddable Go runtime", with `go get` and the import.
- alecthomas/chroma: the README has a chapter "Using the library".
- flosch/pongo2: a template engine, installed with `go get`.
- confluentinc/confluent-kafka-go: the README says to import the `kafka` package.
- pdfcpu/pdfcpu: "a PDF processing library and command-line tool".

## How the protocol was read where it is silent

- A package is public by its import path: the module path and the directory below it. `internal` anywhere in that path
  hides it.
- A directory is a `package main` when all its counted files are. A directory with a library and a generator script that
  is `package main` counts as the library. Its imports are read from all its files, build tags or not, as in the first
  run. So the script's libraries count as needed by the library.
- A module imports another module of the tree when one of its counted files imports a path that the other one owns. That
  holds also when the package itself has no counted file, for example because all its files are generated.
- When two modules of the tree have the same path, the importing module itself wins, and then the first directory by name.
- Property 1 to 6 are judged where the number exists before and after. A change after which it no longer exists is
  written down apart from the verdict.
- Property 3 speaks of one module that is split. Packages taken from two modules into one new module are a merge as well
  as a split, and are written down apart.
- Condition 1 is counted over the pull requests of C2 where the number exists before and after, and condition 6 over
  trees, before and after each counted.
- Condition 5: a commit changes an import when the outside libraries imported by any package are not the same set as
  before, and a place when a package directory, its module, or its being public is not the same.
