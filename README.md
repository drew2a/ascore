# ascore

[![ci](https://github.com/drew2a/ascore/actions/workflows/ci.yml/badge.svg)](https://github.com/drew2a/ascore/actions/workflows/ci.yml)
[![codeql](https://github.com/drew2a/ascore/actions/workflows/codeql.yml/badge.svg)](https://github.com/drew2a/ascore/actions/workflows/codeql.yml)
[![semgrep](https://github.com/drew2a/ascore/actions/workflows/semgrep.yml/badge.svg)](https://github.com/drew2a/ascore/actions/workflows/semgrep.yml)
[![release](https://img.shields.io/github/v/release/drew2a/ascore)](https://github.com/drew2a/ascore/releases/latest)
[![pypi](https://img.shields.io/pypi/v/ascore)](https://pypi.org/project/ascore/)
[![downloads](https://img.shields.io/pypi/dm/ascore)](https://pypistats.org/packages/ascore)
[![license: MIT](https://img.shields.io/github/license/drew2a/ascore)](LICENSE)

ascore reads the imports of a code base and gives its import graph one
number. Watch the number over the years, or let it stop a pull request that
tangles the code.

The number is not a score of architecture yet. It scores one side of it:
which file imports which, how many files are caught in cycles, whether
imports stay inside modules. That side can be measured exactly, with no model
and no network, and the result can be checked against clean-ups that
maintainers announced. A score of architecture itself is where the project
is going.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/demo/demo-dark.gif">
  <img src="docs/demo/demo-light.gif" width="800" alt="A terminal: ascore scores shelljs at 2233, names an import cycle of 32 files and the one import to remove, and after that line is deleted the score is 5663 with no cycles">
</picture>

<details>
<summary>The recording as text</summary>

```console
$ ascore .
2233
$ ascore findings . --limit 1
The score is 2233 of 10000. Findings: 2, the one worth most first.
The points say how much the score gains when that finding alone is fixed. They do not add up exactly.

1. 32 files import each other, directly or through one another, when they load. (+3429.7 points)
   A shortest loop: shell.js → src/common.js → shell.js
   Fix: Remove the imports below, in this order. Move the code that both sides need to a file that imports neither, or pass it in as an argument.
   - src/common.js imports shell.js: line 10 `..`, frees 32 files (+3429.7 points)

1 more finding is not shown. --limit 2 shows them all.
$ sed -i.bak 10d src/common.js
$ ascore compare ../before .
score: 2233 → 5663 (+3430, margin 25)
cycles: 37 → 0
files in cycles: 32 → 0
ok
```

</details>

This is [shelljs](https://github.com/shelljs/shelljs) one commit before its
maintainers [removed the cycle](https://github.com/shelljs/shelljs/pull/1204),
recorded by [a script](docs/demo/make.sh).

<p>
  <a href="docs/trends/clean-ups/cornerstone3D.svg"><img src="docs/trends/clean-ups/cornerstone3D.svg" width="49%" alt="Score trend of cornerstonejs/cornerstone3D: the score jumps by 1445 points when the circular dependencies are removed"></a>
  <a href="docs/trends/clean-ups/metamask-extension.svg"><img src="docs/trends/clean-ups/metamask-extension.svg" width="49%" alt="Score trend of MetaMask/metamask-extension: the score climbs through sixteen months of removing circular dependencies"></a>
</p>

The black line is the change in points since the first month. Both teams set
out to remove their circular dependencies, and orange marks when.
cornerstone3D did it in
[one pull request](https://github.com/cornerstonejs/cornerstone3D/pull/1433),
which reached the default branch two months after the line. MetaMask took
[sixteen months](https://github.com/MetaMask/metamask-extension/issues/29736).
There are [more charts](docs/trends/README.md), of Grafana, Vue and others.

**Draw one for your repository.** You need git and
[uv](https://docs.astral.sh/uv/), which fetches ascore by itself. Give the
script a URL or the path of a local clone:

```sh
uv run https://raw.githubusercontent.com/drew2a/ascore/main/tools/history/history.py https://github.com/pallets/flask
```

This writes `flask.svg` and `flask.csv` to the current directory. Sixteen
years of Flask, one point a month, took 43 seconds on a laptop, and that
includes the clone. The script can also
[go by week or by tag, and mark a date](tools/history/README.md#options).

## How fast it is

One number takes less than a second, even for a code base the size of VS Code:

| Repository | Files | Time |
| --- | --- | --- |
| microsoft/vscode | 10,409 | 540 to 900 ms |
| django/django | 791 | 49 to 91 ms |

These are ten runs on GitHub's own runners, each the best of five scans. Every
pull request to ascore is timed this way, and it fails when a scan goes over
[the budget](docs/tooling.md#the-speed-budget).

Fifteen similar tools were timed on the same repositories, on one laptop.
On microsoft/vscode ascore took 0.35 seconds, the nearest tool 4.2 and
dependency-cruiser 110. The tables, and the two commands that repeat the
measurement, are under [Beside similar tools](docs/tooling.md#beside-similar-tools).

## Install

With [uv](https://docs.astral.sh/uv/), or with `pipx install ascore`:

```sh
uv tool install ascore
```

Or try it once and install nothing:

```sh
uvx ascore .
```

With Node and no Python, `npx` does the same:

```sh
npx ascore-cli .
```

Both packages hold a ready-made program for Linux and macOS, on Intel and ARM.

There is a Docker image:

```sh
docker run --rm -v "$PWD:/src:ro" ghcr.io/drew2a/ascore /src
```

The plain binaries and their SHA-256 sums are on the
[releases page](https://github.com/drew2a/ascore/releases). With a recent Rust
you can also build from source:

```sh
cargo install --git https://github.com/drew2a/ascore
```

## Use

```console
$ ascore .
6412
```

The number runs from 0 to 10000, and higher is better. To see what is behind
it, ask for the full report. It has every part of the score and the worst
offenders by name:

```sh
ascore . --json
```

Compare the number only with another one from the same repository and the same
version of ascore. It is not a grade, and it does not rank one project against
another. Do not save it as a baseline either, because the next version may
count differently. Check out the old commit and measure it again. A scan takes
a fraction of a second.

ascore skips tests, dependencies, build output and whatever `.gitignore`
names. An optional [`ascore.toml`](docs/configuration.md) changes that. It is
also where you declare your layers and packages, so that ascore can tell you
when an import crosses them.

## Fix what ascore found

`ascore findings` lists what lowers the number: where it is, how to fix it and
how many points the fix is worth. The finding worth most comes first.

```console
$ ascore findings . --kind cycle
The score is 6487 of 10000. Findings: 23, the one worth most first.

2. 11 files import each other, directly or through one another, when they load. (+11.0 points)
   A shortest loop: src/main.ts → src/blame.ts → src/emoji.ts → src/main.ts
   Fix: Remove the imports below, in this order. [...]
   - src/emoji.ts imports src/main.ts: line 8 `./main`, frees 9 files (+9.3 points)
   - src/historyProvider.ts imports src/repository.ts: line 8 `./repository`, frees 2 files (+1.7 points)
```

This is the git extension of VS Code, shortened. The text is written so that
an LLM can work from it as it is:

```sh
ascore findings . --limit 5 | claude -p "Fix the first finding. Keep the behaviour."
```

`ascore compare <base> <head> --findings` lists only what the head added.
`--json` prints all of them for a program. [The details](docs/findings.md) say
how the points are counted and what is not listed.

## Check pull requests

Add two steps to a GitHub Actions job that runs on `pull_request`, or copy the
[whole workflow](examples/ascore-pr.yml):

```yaml
- uses: actions/checkout@v4
  with:
    fetch-depth: 2
- uses: drew2a/ascore@v0.10.0
```

The check fails when a pull request does one of these:

- lowers the number by more than 25 points;
- adds a dependency cycle, or pulls more files into an existing one;
- adds an import that your `ascore.toml` forbids.

An ordinary pull request moves the number by a few points and passes. You can
run the same comparison by hand on two directories:

```console
$ ascore compare ../main .
score: 6412 → 6398 (-14, margin 25)
cycles: 3 → 3
files in cycles: 11 → 11
ok
```

[Checking pull requests](docs/pull-requests.md) covers other CI systems, the
margin, the exceptions you can allow, and upgrading ascore.

## What the number means

ascore builds a graph in which every file is a node and every import is an
edge. The score is a weighted mean of seven questions about that graph:

| Question | Weight |
| --- | --- |
| How much of the code is caught in dependency cycles? | 22 % |
| Do imports stay inside modules? | 17 % |
| How much of the code base does an average file drag along? | 17 % |
| Do a few files know too much? | 13 % |
| Do imports respect the packages and layers you declared? | 11 % |
| Is there code nothing uses? | 11 % |
| Are the folders others depend on the abstract ones? | 9 %, and 0 % in Python |

A question that cannot be asked of your code is left out, and the others share
its weight. The two about declared layers and unused code wait for your
`ascore.toml`. Style, formatting and the inside of functions do not count.

[What the number means](docs/score.md) has the formulas, the
[limits](docs/score.md#limits) and the [research](docs/score.md#credits) they
come from.

## What you can rely on

- **It is private.** ascore never opens a network connection. There is no
  telemetry and no update check.
- **It is repeatable.** The same files give the same number on every run and
  [every machine](docs/score.md#why-it-is-the-same-everywhere).

## Languages

| Language | Status | Checked on |
| --- | --- | --- |
| **TypeScript**, **JavaScript** | ✅ Supported | 81 pull requests |
| **Python** | ✅ Supported | 84 pull requests |
| **Rust** | ✅ Supported | 124 pull requests |
| **Vue**, **Svelte**, **Astro** | ✅ Supported: the scripts of a component | 4 repositories |
| **Go** | ✅ Supported | 128 pull requests |
| **Java**, **Kotlin** | 📋 [Planned](https://github.com/drew2a/ascore/issues/6) | |
| **C#** | 🔬 [Research](https://github.com/drew2a/ascore/issues/7) | |

A language is supported when its rules were checked on merged pull requests of
open-source projects. A repository in several languages gets one graph and one
number. [How ascore reads each language](docs/languages.md) has the details.

## More

- [Issues](https://github.com/drew2a/ascore/issues): what comes next
- [Architecture](docs/architecture.md): how ascore is built
- [Tooling](docs/tooling.md): the libraries it stands on, and the ones it passed over
- [Releases](docs/releases.md): how versions are cut and what they promise

ascore is free under the [MIT license](LICENSE).
