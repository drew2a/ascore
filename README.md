# ascore

[![ci](https://github.com/drew2a/ascore/actions/workflows/ci.yml/badge.svg)](https://github.com/drew2a/ascore/actions/workflows/ci.yml)
[![codeql](https://github.com/drew2a/ascore/actions/workflows/codeql.yml/badge.svg)](https://github.com/drew2a/ascore/actions/workflows/codeql.yml)
[![semgrep](https://github.com/drew2a/ascore/actions/workflows/semgrep.yml/badge.svg)](https://github.com/drew2a/ascore/actions/workflows/semgrep.yml)
[![release](https://img.shields.io/github/v/release/drew2a/ascore)](https://github.com/drew2a/ascore/releases/latest)
[![license: MIT](https://img.shields.io/github/license/drew2a/ascore)](LICENSE)

ascore reads the imports of a code base and gives its architecture one
number. Watch the number over the years, or let it stop a pull request that
tangles the code.

<p>
  <a href="docs/trends/clean-ups/cornerstone3D.svg"><img src="docs/trends/clean-ups/cornerstone3D.svg" width="49%" alt="Architecture trend of cornerstonejs/cornerstone3D: the score jumps by 1445 points when the circular dependencies are removed"></a>
  <a href="docs/trends/clean-ups/metamask-extension.svg"><img src="docs/trends/clean-ups/metamask-extension.svg" width="49%" alt="Architecture trend of MetaMask/metamask-extension: the score climbs through sixteen months of removing circular dependencies"></a>
</p>

The black line is the change in points since the first month. Both teams set
out to remove their circular dependencies, and orange marks when.
cornerstone3D did it in
[one pull request](https://github.com/cornerstonejs/cornerstone3D/pull/1433),
which reached the default branch two months after the line. MetaMask took
[sixteen months](https://github.com/MetaMask/metamask-extension/issues/29736).
There are [more charts](docs/trends/README.md), of Grafana, Vue and others.

**Draw one for your repository.** [Install ascore](#install) and
[uv](https://docs.astral.sh/uv/), and give the script a URL or the path of a
local clone:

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

## Install

Download the binary. This one is for Linux on x86-64:

```sh
curl -fsSL -o ascore https://github.com/drew2a/ascore/releases/latest/download/ascore-linux-x86_64
chmod +x ascore
sudo mkdir -p /usr/local/bin
sudo mv ascore /usr/local/bin/
```

For other machines, put `ascore-linux-aarch64` or `ascore-macos-arm64` at the
end of the URL. The Linux binaries are static and run on any distribution.
Every [release](https://github.com/drew2a/ascore/releases) has a `SHA256SUMS`
file, and `sha256sum --check --ignore-missing SHA256SUMS` checks the download
under its original name.

With Docker there is nothing to install:

```sh
docker run --rm -v "$PWD:/src:ro" ghcr.io/drew2a/ascore /src
```

With a recent Rust you can build it from source:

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

## Check pull requests

Add two steps to a GitHub Actions job that runs on `pull_request`, or copy the
[whole workflow](examples/ascore-pr.yml):

```yaml
- uses: actions/checkout@v4
  with:
    fetch-depth: 2
- uses: drew2a/ascore@v0.6.0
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
| **Rust** | 🚧 [Next](https://github.com/drew2a/ascore/issues/5) | |
| **Vue**, **Svelte**, **Astro** | 📋 [Planned](https://github.com/drew2a/ascore/issues/2) | |
| **Go** | 📋 [Planned](https://github.com/drew2a/ascore/issues/4) | |
| **Java**, **Kotlin** | 📋 [Planned](https://github.com/drew2a/ascore/issues/6) | |
| **C#** | 🔬 [Research](https://github.com/drew2a/ascore/issues/7) | |

A language is supported when its rules were checked on merged pull requests of
open-source projects. A repository in several languages gets one graph and one
number. [How ascore reads each language](docs/languages.md) has the details.

## More

- [Roadmap](ROADMAP.md): what comes next, and why in that order
- [Architecture](docs/architecture.md): how ascore is built
- [Tooling](docs/tooling.md): the libraries it stands on, and the ones it passed over
- [Releases](docs/releases.md): how versions are cut and what they promise

ascore is free under the [MIT license](LICENSE).
