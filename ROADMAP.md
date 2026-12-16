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
move. The signal is about as strong: a removed cycle is worth 18.5 points at
the median, and 5 of the 56 measured pull requests that removed one lost points.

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

It also showed imports that ascore did not see, and now does:

- an import of `a.b.c` also runs `a/__init__.py` and `a/b/__init__.py`, and
  counts for cycles and reachability;
- package roots without a `pyproject.toml`, as in executorch and truenas, are
  found;
- a stub `b.pyi` beside `b.py` is not a file of the graph.

Five known restructurings are on [monthly charts](docs/trends/python-clean-ups.md).
Version 5 of the score was released in ascore 0.5.0 on 2026-12-16, and
version 6, which scans Python packages named like JavaScript output, in 0.6.0
on the same day.

## 2. Say what to fix

- `compare` names every new cycle file and every new boundary violation, and
  the files of a cycle that only lowers the score: done
  ([issue 30](https://github.com/drew2a/ascore/issues/30)).
- Findings in a form a person or an LLM can act on: each violation with its
  place and what can be done about it
  ([issue 15](https://github.com/drew2a/ascore/issues/15)).

## 3. Put our own house in order

- Hold the speed promise with a test: done
  ([issue 32](https://github.com/drew2a/ascore/issues/32)). A CI job scans one
  well-known repository per language, pinned to a commit, and fails when the
  scan takes longer than that language's budget.
- Move the report types out of `metrics.rs`: done. It removed two import
  cycles between ascore's own modules
  ([issue 31](https://github.com/drew2a/ascore/issues/31)).
- Small clean-ups, in the same issue: done. The languages are counted outside
  `metrics.rs`, and a test holds the rule about default exclusions. Names such
  as `build` and `playwright` now hide JavaScript files only, because Python
  packages are called that too.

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
