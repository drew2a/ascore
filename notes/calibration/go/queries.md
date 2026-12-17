# How the lists were collected

Every query was run as `gh search prs "<query>" --language Go --merged --match title --limit 200 --json repository,number,title`.
The search matches words, not phrases, so the results are wide and were cut by title afterwards. No score was looked at.

## Set A

Queries: "remove dependency on package", "decouple package", "decouple packages", "decouple",
"break dependency between packages", "break dependency", "break dependency on package",
"remove import of", "remove import of package", "remove import", "avoid import cycle", "break import cycle",
"import cycle", "cyclic dependency", "circular dependency", "remove dependency", "remove dependency on",
"remove dependency between packages", "remove dependency from package to", "dependency on package",
"move to own package to remove dependency".

Cut by title: the title must say that a dependency, import or cycle between packages is removed or
avoided, with packages, imports or paths named. Left out by title: removals of a third-party library
(`pkg/errors`, `testify`), changes of `go.mod`, build or CI changes, import features of products ("remove import
job"), import checkers and linters, and fixes of build errors that do not name a package. 437 titles passed the
word filter; 117 were chosen by reading them, at most three from one repository, in the order of the search
output. Titles with Cyrillic letters dropped: 0.

## Set C

Queries: "docs:", "update README", "fix typo in docs", "update documentation", "docs: fix", "docs: update",
"improve documentation".

The titles were filtered for documentation words, then shuffled with a fixed seed. Repositories were taken in that
order if they have at least 1000 stars (checked with `gh api repos/<name>`), one pull request from each, until 45.
One title that is about code ("refactor extension loading and improve documentation") was left out. Titles with
Cyrillic letters dropped: 0.
