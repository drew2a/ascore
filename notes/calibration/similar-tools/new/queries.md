# How the lists of the new set were collected

Collected on 21 December 2026 by the rules of `../protocol.md`. No tool was run on any candidate and no diff was
read: the title and the names of the changed files decided.

Every query was run as `gh search prs "<query>" --language <TypeScript|Python|Rust> --merged --match title --limit 200 --json repository,number,title`.
The search matches words, not phrases, so the results are wide and were cut by title afterwards.

## Excluded repositories

832 names found in the files of `notes/calibration/` (the columns that name a repository, GitHub links, and
`owner/name` in the notes), plus the repositories that the cleanup charts name only by their short name. The list
errs on the side of excluding too much.

## Set A

Queries, in this order: "circular dependency", "circular import", "import cycle", "cyclic import",
"cyclic dependency", "break cycle", "remove circular", "fix circular import", "dependency cycle", "module cycle",
"circular dependencies", "circular imports", "import cycles", "break circular", "cyclic dependencies",
"circular reference between modules", "resolve circular", "eliminate circular", "untangle imports",
"avoid circular import", "break import cycle", "cycle between modules".

| Step | TypeScript | Python | Rust |
| --- | --- | --- | --- |
| returned by the queries | 3050 | 3233 | 1770 |
| different pull requests | 2117 | 2266 | 1107 |
| not from an excluded repository | 2017 | 2093 | 902 |
| no Cyrillic letters in the title | 2017 | 2092 | 902 |
| the title speaks of a cycle of imports, dependencies or modules | 1762 | 1946 | 834 |
| no word for a detector, packages, crates or data | 1483 | 1697 | 624 |
| Rust only: the title speaks of modules or imports | | | 271 |
| accepted by reading the titles | 101 | 83 | 132 |
| looked at before the list was full | 49 | 67 | 107 |
| chosen | 45 | 45 | 45 |

The two word filters are regular expressions, applied before the reading. Titles were read in the order of the
search output only as far as was needed: the first 130 filtered titles for TypeScript, the first 149 for Python,
all 271 for Rust.

Left out by reading: features, detectors, diagnostics, documentation, tests and plans; cycles in infrastructure
templates, package managers, build output, task or data fields; titles about how a compiler or bundler treats
cycles; titles that only silence a warning or mention a cycle among other things. A title that says "circular
dependency" and names nothing that is clearly not code was accepted.

A chosen pull request changes at least one source file outside tests, and source files (tests included) are at
least half of the changed files that are not `.md`, lock files or manifests. Taken as manifests: `package.json`,
`tsconfig*.json`, `Cargo.toml`, `pyproject.toml`, `setup.py`, `setup.cfg`, `Pipfile`, `requirements*.txt`. At most
two from one repository. No star minimum.

## Set C

Queries: "docs:", "update README", "fix typo in docs", "update documentation", "docs: fix", "docs: update",
"improve documentation".

| Step | TypeScript | Python | Rust |
| --- | --- | --- | --- |
| returned by the queries | 1400 | 1400 | 1400 |
| different pull requests | 1347 | 1361 | 1355 |
| not from an excluded repository | 1320 | 1337 | 1333 |
| no Cyrillic letters in the title | 1318 | 1334 | 1331 |
| the title has "doc", "docs", "documentation" or "readme" | 1315 | 1330 | 1327 |
| looked at before the list was full | 263 | 335 | 203 |
| chosen | 22 | 22 | 22 |

The filtered titles were shuffled with seed 1 and taken in that order, from repositories with at least 1,000 stars,
at most two from one repository, if no source file outside tests is changed. Titles with "feat" or "refactor" were
to be left out, and two more that are about code were: "fix: notify on docs/docs folder only" and a dependency
bump, "update documentation and frontend tooling dependencies".

The rule of at least 20 source files before and after is not checked here: it is applied when the pull requests
are measured.
