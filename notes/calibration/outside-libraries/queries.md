# How the lists were collected

Every query was run on 30 December 2026 as `gh search prs "<query>" --language Go --merged --match title --limit
200 --json repository,number,title`. The search matches words, not phrases, so the results are wide and were cut by
title afterwards. No footprint was looked at.

## Set A

Queries: "separate go module", "split into separate module", "own go.mod", "separate go.mod", "nested module",
"nested go module", "submodule to reduce dependencies", "move to separate module", "move to own module", "separate
module dependencies", "split module", "split go module", "split go.mod", "reduce dependencies module", "reduce
dependencies go.mod", "into its own module", "into its own go module", "to its own module", "own go module",
"extract module", "extract go module", "standalone go module", "standalone module", "dedicated go module",
"independent go module", "multi-module", "go submodule", "add go.mod to", "add go.mod examples", "separate module
examples", "isolate dependencies module", "different go module", "separate modules".

The queries gave 1672 titles. Cut by title: the title must say that code of the repository is moved, split or
extracted into a Go module of its own, or is given a `go.mod` of its own. Tools, tests and examples count as code.
Left out by title: a new module that nothing was moved to, a module that is merged back, CI, cache, lint and
release changes, products that handle modules, and backports of a pull request that is in the results already.

Few titles also say why. The 31 titles found by reading that name the dependencies as the reason, or name the
library that is kept apart, were taken first. The search output has many more that say only that a module is split. A word filter kept 265
titles, these were put in random order with a fixed seed (1), and were read in that order until the list had 60, at
most three from one repository. Five read titles were left out because they do not say that code moves to a module.
So 29 of the 60 titles do not state the purpose that the protocol names.

## Set B

Queries: "remove dependency on pkg/errors", "remove pkg/errors", "replace pkg/errors", "drop pkg/errors", "drop
testify", "remove testify dependency", "replace with standard library", "replace with stdlib", "use stdlib instead
of", "use standard library instead of", "remove third-party dependency", "remove external dependency", "remove
dependency on library", "remove logrus", "replace logrus with slog", "replace zap with slog", "remove dependency on
logrus", "drop dependency on", "remove go-multierror", "replace golang.org/x/exp slices", "replace gorilla/mux with
net/http", "remove gorilla/mux", "remove cobra dependency", "remove viper dependency", "replace uuid library",
"remove samber/lo", "remove go-homedir", "remove dependency github.com", "drop github.com dependency", "replace
github.com with", "remove yaml dependency", "migrate to log/slog", "replace ioutil errors stdlib", "remove
unmaintained dependency", "get rid of dependency".

The queries gave 803 titles, and a word filter kept 766. More than a third of them are about `pkg/errors` and
`testify`. To mix the libraries, the titles of each query were put in random order with a fixed seed (1), and one
title was read from each query in turn until the list had 60, at most three from one repository.

Cut by title: the title must say that a third-party library is removed, or replaced by the standard library. A
package of `golang.org/x` counts as third-party. Left out by title: a library replaced by another library, a
removal in one named part of the repository only, removals that name no library and do not mention the standard
library, moves to `log/slog` that do not say what is removed, packages of the project itself, tools and services
that are not Go libraries.

Titles that say `testify` is removed were kept, although the measure leaves test files out and cannot see them. The
rule is about the title, and the list was not fitted to the measure.

## Set C

`../go/listC.tsv`, used as it is. How it was collected: `../go/queries.md`.

## Set D

Not a search. `measure.py` takes every commit without merges whose author name contains "Redko" from the two clones.
