# Roadmap

Written 2026-12-15. ascore reads TypeScript, JavaScript and Python. The next
work goes into trust in the number and into telling the user what to fix,
before more languages. The order below is the order of work. There are no
dates.

The reasons are in two places: [docs/architecture.md](docs/architecture.md)
says what a full reading of the source showed, and
[notes/journal.md](notes/journal.md) holds the calibration (in Russian).

## Why this order

The calibration on 81 pull requests showed two things. The cycle count is
reliable: a change of documentation or tests never moved it, and no pull
request that removed a cycle lost points for it. The one number is weaker: a
removed cycle is worth 18 points at the median, a refactoring for modularity
6.5, and the monthly noise of an active project can reach a thousand. All of
that was measured on TypeScript. A Python score has no calibration behind it
yet.

So the strong part of ascore today is the pull-request rule: no new cycles,
no new boundary violations. The number is a trend to watch. The roadmap
makes the rule more useful and the number better founded, and adds languages
after that.

## 1. Calibrate Python

[Issue 29](https://github.com/drew2a/ascore/issues/29). Measure Python pull requests the way the TypeScript ones were measured:
a set where a cycle was removed, and a control set of documentation and test
changes. Decide three things with the numbers:

- whether an import inside a function is a runtime edge (Python code uses it
  to break a cycle on purpose);
- whether an empty `__init__.py` is a file of the graph;
- whether the main-sequence metric means anything where few classes are
  abstract.

Done when the journal has the table and the README says what a Python score
was checked against.

## 2. Say what to fix

- `compare` names every new cycle file and every new boundary violation.
  Today it finds them in lists cut to 50 entries and can fail a pull request
  without naming the cause ([issue 30](https://github.com/drew2a/ascore/issues/30)).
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
