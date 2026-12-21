# Checking pull requests

How `ascore compare` decides, and how to run it in GitHub Actions or any other CI.

## Compare, do not store

The number is for comparing, not for keeping. It means something only next
to another number measured by the same ascore version. That is the base of a
pull request against its head, or this week against last week measured again
today. Do not store it as a record in the repository, a database or a
dashboard. The next release may score the same tree differently, and a saved
number then says nothing. When you need a baseline, check out the old commit
and measure it again. A scan takes a fraction of a second.

## The rule

```sh
ascore compare <base> <head>             # two directories
ascore compare base.json head.json       # or two reports written by --json
ascore compare <base> <head> --margin 40 --allow-new-cycles --allow-new-violations
```

```console
$ ascore compare ../main .
score: 6412 → 6398 (-14, margin 25)
cycles: 3 → 3
files in cycles: 11 → 11
boundary violations: 2 → 2
unused exports: 31 → 30, unreachable files: 4 → 4
ok
```

The `boundary violations` line appears when either side has boundary rules
(see [`boundaries`](score.md#definitions)). When the number went
up, the lines under `new boundary violations:` name each import that is in
the head's list and not in the base's, as `  <from> → <to> (<rule>)`. Files
that are new in a cycle are named the same way. Each list stops at 50 lines,
and `compare --json` has all of them. A side given as a `--json` report may
name only a part of its findings, and the output then says that the list may
be incomplete.

The `unused exports` line appears when either side measures dead code, and
that needs `entries`. The line only reports. Dead code never fails `compare`
by itself. It acts through the score.

When both sides are directories, `entries`, `packages` and `layers` are read
from the head's `ascore.toml` and applied to both sides. The base's own
values for these three keys are ignored. If the head sets none of them,
neither side is measured on them. Here is the reason. A pull request that
introduces rules would otherwise be compared against a base measured without
them, and the difference in the score would come from the new rules and not
from the change to the code. Measuring both sides by the same rules compares
like with like. Everything else in the base's `ascore.toml` (`exclude`,
`include_tests`, `default_excludes`) still comes from the base's own file. A
side given as a `--json` report is used as it is.

`compare --findings` adds what the head has to undo: every cycle, violation,
god file and piece of dead code that the base does not have, with the imports
to change and the points that the fix gives back. Nothing is cut. It needs two
directories, because a `--json` report does not hold the imports.
[The findings](findings.md#what-a-pull-request-added) say what counts as new.

`compare` exits 1 when any of these is true, and 0 otherwise:

- the head scores more than the margin below the base;
- the head has more dependency cycles than the base;
- the head has more files in dependency cycles than the base. A cycle can
  get worse without a new one appearing, when a changed import pulls more
  files into an existing group;
- the head has more boundary violations than the base.

`--allow-new-cycles` turns the cycle rules off, and `--allow-new-violations`
turns the last one off. `compare.allow_new_violations = true` in the head's
`ascore.toml` does the same.

The default margin is 25 points, which is 0.25 % of the scale. The score is
built so that an ordinary pull request, with a few files and a few imports,
moves it by a handful of points at most. On the code bases it was tried on,
from a hundred files to a few thousand, the move was 0 to 6 points. A real
structural step back moves it by tens or hundreds. That is a new tangle, or
a file that starts importing half the code base, or a folder boundary that
dissolves.

25 sits between the two. It lets normal work through and never asks for an
override, and it still catches the second kind in a single pull request. A
margin of 0 would fail honest pull requests for noise. A slow slide of small
drops is a different problem. Catch it by comparing against a fixed older
base from time to time.

## In GitHub Actions

The check is one step after the checkout:

```yaml
- uses: actions/checkout@v4
  with:
    fetch-depth: 2
- uses: drew2a/ascore@v0.10.0
```

[`examples/ascore-pr.yml`](../examples/ascore-pr.yml) is the whole workflow.
Copy it to `.github/workflows/ascore.yml`. On every pull request the action
downloads the ascore release of its own version and verifies its SHA-256.
The sums are written in the action's own commit, in `action.lock`. Then it
measures the base branch and the pull request merged into it, and it fails
the check when `compare` fails. The verdict appears in the summary of the
run, and when the check fails, so does what the pull request added and how to
undo it. The download is the only network call.

The action takes three inputs, and none is required. `margin` and
`allow-new-cycles` override the pull request's `ascore.toml`. `directory`
scores one directory of the repository and not all of it.

It runs on the Linux runners, x86-64 and ARM, and on the macOS ARM runners.
On `ubuntu-latest` the step adds about half a second to a job: 0.5 s
measured on this repository, of which the comparison itself took 0.06 s and
the download most of the rest.

## In any other CI

Anywhere else the same takes four lines. Compare clean trees, so that local
leftovers cannot matter:

```sh
mkdir base head
git archive "$BASE_SHA" | tar -x -C base
git archive "$HEAD_SHA" | tar -x -C head
ascore compare base head
```

Where a job runs containers more easily than it downloads binaries, the
Docker image replaces the last line:

```sh
docker run --rm --network none -v "$PWD:/src:ro" ghcr.io/drew2a/ascore:0.10.0 compare /src/base /src/head
```

The image is 3.9 MB for one architecture, so the job pays for one small pull
and for the start of a container.

## When ascore itself changes

A new ascore version may score the same tree differently. Formulas get
better, a language is added, a resolution rule is fixed. Three rules keep
the pull-request check honest through that:

1. Measure both sides with the same binary, in the same run. Never keep
   yesterday's number as the baseline. The reference workflow follows this
   rule. So upgrading ascore is an ordinary pull request that changes the
   version of the action, and it cannot fail because of the upgrade.
2. Pin the version, and do not run "latest". The action at one tag always
   runs the ascore of that tag and checks its SHA-256. Then the number
   changes only when you decide to upgrade.
3. Every report carries a `score_version`. It goes up whenever a release
   changes the number any tree can get, and the release notes say so.
   `compare` refuses two reports with different `score_version`s. It will
   not compare numbers that do not mean the same thing.
