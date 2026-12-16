# Roadmap

Written 2026-12-15, updated 2026-12-16 after the Python calibration.
ascore reads TypeScript, JavaScript and Python. The next
work goes into trust in the number and into telling the user what to fix,
before more languages. The order below is the order of work. There are no
dates.

The reasons are in two places: [docs/architecture.md](docs/architecture.md)
says what a full reading of the source showed, and
[notes/journal.md](notes/journal.md) holds the calibration (in Russian).

## Why this order

The calibration on 81 TypeScript pull requests showed two things. The
cycle count is reliable: a change of documentation or tests never moved it, and no pull
request that removed a cycle lost points for it. The one number is weaker: a
removed cycle is worth 18 points at the median, a refactoring for modularity
6.5, and the monthly noise of an active project can reach a thousand.

Python was measured the same way on 84 pull requests. The control set did not
move. The signal is weaker: a removed cycle is worth 6 points at the median,
and 5 of the 52 measured pull requests that removed one lost points.

So the strong part of ascore today is the pull-request rule: no new cycles,
no new boundary violations. The number is a trend to watch. The roadmap
makes the rule more useful and the number better founded, and adds languages
after that.

## 1. Finish Python

[Issue 29](https://github.com/drew2a/ascore/issues/29). The calibration is
done, on 59 pull requests that removed a cycle and 25 that changed only
documentation or tests. It settled three things:

- a cycle that needs an import inside a function costs half;
- an empty `__init__.py` is not a file of the graph;
- the main-sequence metric has no weight in Python.

It also showed imports that ascore does not see. They come next, before a
release, because they move Python scores and version 5 of the score is not
released yet:

- an import of `a.b.c` also runs `a/__init__.py` and `a/b/__init__.py`, and
  the graph has no edge to them. This hid the cycle in 6 of the 59 pull
  requests;
- the package root is not found in executorch, spack and truenas, so most
  of their imports count as external;
- a stub `b.pyi` beside `b.py` is an orphan.

Done when each of the three is decided with numbers from the same pull
requests.

## 2. Say what to fix

- `compare` names every new cycle file and every new boundary violation.
  Today it finds them in lists cut to 50 entries and can fail a pull request
  without naming the cause ([issue 30](https://github.com/drew2a/ascore/issues/30)).
  A cycle through a Python import inside a function, or through an unmarked
  type import, lowers the score and is named nowhere. The same issue covers
  it.
- Findings in a form a person or an LLM can act on: each violation with its
  place and what can be done about it
  ([issue 15](https://github.com/drew2a/ascore/issues/15)).

## 3. Put our own house in order

- Hold the speed promise with a test ([issue 32](https://github.com/drew2a/ascore/issues/32)). A CI job scans one
  well-known repository per language, pinned to a commit, and fails when
  the scan takes longer than that language's budget. Today the README
  promises speed and nothing checks it.
- Move the report types out of `metrics.rs` ([issue 31](https://github.com/drew2a/ascore/issues/31)). This
  removes two import cycles between ascore's own modules.
- Small clean-ups, in the same issue: count languages in the walk, remove a
  method without callers, hold the rule about default exclusions with a
  test.

## 4. Read Rust, and check ascore with ascore

- Finish the language interface first
  ([issue 1](https://github.com/drew2a/ascore/issues/1)): what a file
  declares, what an import of a package becomes, and one answer per resolved
  import.
- Read Rust ([issue 5](https://github.com/drew2a/ascore/issues/5)). ascore's
  own pull-request check then scans ascore. Today it scans the demo and the
  calibration scripts.

## Later, when someone needs it

Each of these is a reader, a calibration and a speed budget, not a reader
alone.

- Vue, Svelte and Astro components
  ([issue 2](https://github.com/drew2a/ascore/issues/2)).
- Go ([issue 4](https://github.com/drew2a/ascore/issues/4)). The compiler
  forbids import cycles there, so the best-founded part of the score is
  always 1.
- Java and Kotlin ([issue 6](https://github.com/drew2a/ascore/issues/6)).
- C# ([issue 7](https://github.com/drew2a/ascore/issues/7)), research first.

## Not planned

Measures inside a function (complexity, duplication), style and lint. ascore
measures structure between files.
