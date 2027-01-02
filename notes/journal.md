# Journal: how we checked that ascore does not lie

Working notes for a future article. Written as things happen, in the order of
events. The numbers are exact, and conclusions are marked as conclusions.
Mistakes are left in: without them the story looks smoother than it was.

The journal has no absolute scores of other people's repositories, on
purpose: only changes. The source numbers sit alongside, in `calibration/`.
Without them the formula cannot be recomputed.

## 14 December 2026. The charts that caught us

### How it started

The task was a pastime, issue 21: draw how the ascore number moved over the
history of well-known open-source repositories. In the spirit of
git-of-theseus. For the README and for fun.

The conditions in the task were strict and, as it turned out, they saved us.
The axis shows not the number itself but the change from the first point. One
chart per repository. No "who is better" tables.

### The tool

`tools/history/history.py`, 229 lines, Python and matplotlib. It takes the
last commit of each month (or week, or every tag), pulls the tree out through
`git archive`, scores it with one and the same binary, and draws an SVG. It
takes the three biggest jumps, goes through the commits, and labels the
culprit.

The first version of the culprit search followed the first-parent line and
named a merge commit as the cause: "Merge pull request #220". Formally right,
useless in substance. The second version steps into the merged branch.

Speed: 45 points over four years of history are scored and drawn in 4.4
seconds on an Apple M3. The culprit search for four jumps adds 17 seconds. The
helper model reported "a minute or two". The measurement did not confirm
that: it had timed the first launch, when matplotlib was being installed.

Reproducibility is checked: two runs give SVGs that match to the byte.

### What the charts showed

Four repositories: `anthropics/anthropic-sdk-typescript`,
`openai/openai-node`, `openai/openai-agents-js`, `vuejs/core`.

The first reading went like this:

- Anthropic SDK: minus 1,669 points from the first point. Acyclicity fell by
  0.66. 240 files out of 600 sit in cycles.
- OpenAI SDK: minus 1,775. A collapse at the merge of the fourth version,
  minus 2,676 in a single step.
- `openai-agents-js`: minus 198 while growing from 255 to 805 files.
- `vuejs/core`: plus 138 over eight years.

A conclusion suggested itself: the structure of generated SDKs rots, and that
of hand-written ones holds. It was a handsome conclusion. The owner proposed
calling people from those companies into the pull request: maybe they would
offer a job.

### The question that changed everything

The owner asked: can we say from these charts that the metric is correct?

The honest answer was "no". The charts show sensitivity (the jumps match real
restructurings) and stability (the line lies flat when the structure is left
alone). They do not show correctness: we had no outside truth to check
against.

Right then a line from our own Limits section came back to mind: an import
used only as a type counts as a real one unless it is written with
`import type`. SDKs have a lot of types. How many of the 240 files are tied
together by types alone, nobody had checked.

Tagging those people was put off. We decided to check first.

### The check: 240 files turn into 18

We did not write an analyzer of our own. We took a ready-made rule,
`@typescript-eslint/consistent-type-imports`, with autofix. It rewrites into
`import type` those imports that are needed only as types. Nothing else in
the code was changed.

| | Anthropic before | after | OpenAI before | after |
| --- | --- | --- | --- | --- |
| files in cycles | 240 | 18 | 86 | 18 |
| cycle groups | 4 | 1 | 20 | 1 |
| acyclicity | 0.336 | 0.818 | 0.618 | 0.825 |
| ascore score | | +1,206 | | +519 |

A typical line: `import { BaseAnthropic } from '../client'` in
`src/core/resource.ts`. `BaseAnthropic` stands there in a field description
and in a constructor parameter. The compiler erases such an import. When the
program runs, this cycle does not exist.

The Anthropic chart fell by 1,669 points. 1,206 of them came back from
placing the word `type`. Almost three quarters of the "degradation" was the
tool's short sight.

OpenAI has one real cycle: 18 files of a nested third-party library,
`zod-to-json-schema`, recursive by design.

The moral for the article: we nearly sent engineers we did not know a chart with
an accusation that was three quarters false. What stopped us was not a tool.
It was the question "why do we believe this".

### The fix

The Limits section said that an import of a type can be told from a real one
only by type analysis, and that costs more than the whole scan. That proved
untrue: the eslint rule gets by with scope analysis.

We did the same in ascore with the ready-made `oxc_semantic` (pull request
25). In a TypeScript file an import counts as erased if none of its names is
used as a value.

Checking the fix: the new binary on the untouched SDK sources gave exactly
the same numbers as the old one on the sources after eslint. 18 files, 1
group, 11 cycles for Anthropic; 18, 1 and 19 for OpenAI. Two independent
methods agreed on every import.

The price: parsing 600 files took 6.1 ms before and 6.6 ms after.

Traps we had to account for:

- `verbatimModuleSyntax` and its older forms: the compiler does not erase the
  import. The guess is switched off there.
- `emitDecoratorMetadata`: the compiler writes the parameter types of a
  decorated class into the running code. This is how Angular and NestJS
  inject dependencies, and their cycles are real. The first version of the
  fix did not account for this and would have erased real cycles in such
  projects. Noticed while reading the diff.
- Test stubs in which a name was imported and not used had to be extended:
  such an import is now erased, as the compiler erases it.

`score_version` went up from 3 to 4: the same tree can now get a different
number.

### The same charts after the fix

| Repository | Total before | Total after | Files in cycles: was | now |
| --- | --- | --- | --- | --- |
| anthropic-sdk-typescript | −1,669 | −463 | 240 | 18 |
| openai-node | −1,775 | −1,256 | 86 | 18 |
| openai-agents-js | −198 | +117 | 123 | 19 |
| vuejs/core | +138 | −439 | 93 | 93 |

Observations:

- The 2023 jumps of both SDKs did not move by a single point (−933, −1,003,
  +1,391; −2,676). Those cycles were real. What was imaginary was the later
  slide.
- `openai-agents-js` changed sign: it tripled in size and got cleaner.
- `vuejs/core` went into the red. At the end the same 93 files sit in real
  cycles, but at the first point some of the cycles turned out to be
  imaginary, and the start rose. The fix flatters no one, and that is an
  argument in its favour.

The second weakness the charts exposed, and which has not been touched yet: a
tree of three to five files gets a high score for being small. The first
point of both SDKs is exactly that. So the number depends on size.

### What the literature says

The survey was done by a helper, and some of the papers are visible only
through their abstracts.

- There are no labelled sets with architecture ratings for JS/TS.
- The only labelling made by people: the recovered architectures of Bash,
  ITK, Chromium, Hadoop (Garcia, Tan). C, C++, Java.
- For cycles: Oyetoyan (Eclipse, ActiveMQ), Mo and Kazman (19 projects). Files
  in cycles break more often and change more often.
- Against graph metrics in general: a replication of Zimmermann's work on
  three Java projects. In predicting the next release they are no better than
  ordinary ones.
- Martin's metrics: a mixed result. In our formula their weight is small, 8
  percent.
- Propagation cost: nobody has tested it against defects. In our formula its
  weight is 16 percent. It is the worst-founded place in the formula.

The owner's conclusion: the benchmarks live in Java, so Java can be bolted on
later. The seam for a language is there in the code. The catch: classes of
one package in Java see each other without `import`, so a graph built from
imports alone will lose the links inside a package.

### Calibration: what is running

1. A set of merged pull requests from open-source repositories. Three groups:
   the authors write "removed a circular dependency" (up to 25), a
   restructuring for modularity is declared (10), and a control made of
   documentation and test edits (15), where the score must not move.
2. The owner's idea: known stories of "it was bad, they came and
   restructured". A tool for trends is bound to see a step up there. The
   conditions: the restructuring is declared by the authors themselves and is
   specifically about structure; the expectation is written down before the
   measurement and fixed with a file checksum.

No results at the time of writing.

### Mistakes and mishaps of this day

- The first helper dropped the work halfway and said so honestly. It had to
  be brought back.
- I ran `cargo fmt` in a project that is not formatted with it. 29 files
  changed. I rolled it back.
- The report "the check took 60 seconds and 6 calls", about installing eslint
  and running two repositories, looked too smooth. I recounted it myself: it
  held. It was still right to check.

### State at the end of the entry

- Pull request 24: the tool and four charts. The text under the charts
  already says which part of the SDK's fall is imaginary.
- Pull request 25, draft: the fix for the blindness to types.
- The charts in the README must be redrawn after the release of the version
  with `score_version` 4.

## The night into 15 December 2026. First calibration: 81 pull requests

### The set

A helper used GitHub search to collect merged pull requests from open-source
repositories and measured the tree before the merge and after it. No more
than three per repository. Six were thrown out: fewer than 20 files, or a
failed request.

- Set A, 35 pull requests from 32 repositories: the title says a circular
  dependency between files was removed.
- Set B, 24 pull requests: the title declares a restructuring for
  modularity.
- Set C, 22 pull requests: documentation-only or test-only edits. The
  control.

A caveat about the quality of the set: starred repositories with such titles
turned out to be few, and the bar of "a few hundred stars" had to be lowered
to 30-300. Some projects are small, some were written by models.

### Results, old binary (score_version 3)

| Set | Score rose | unchanged | fell | median |
| --- | --- | --- | --- | --- |
| A, removed a cycle | 24 | 8 | 3 | +21 |
| B, restructuring | 18 | 1 | 5 | +6.5 |
| C, control | 0 | 22 | 0 | 0 |

The cycle count in set A: it decreased in 22 cases, did not change in 13, and
never grew.

### What it means

The control is clean: 22 out of 22. An edit to documentation or tests does
not touch the score.

The main observation: there is not one case where the cycles became fewer and
the score fell. That was the case we feared most. The README says plainly
that it is possible (a cycle closed along a long chain shortens that chain).
In 35 real fixes it did not turn up.

The three falls in set A (−33, −3, −10) all came with the cycle count
unchanged.

### Why in 13 cases the cycles were "not removed"

Seven were examined. The causes differ and are instructive:

- the fix was in `.gts` files, which ascore does not read;
- the "cycle" was between pieces of a rollup build, not between sources;
- the cycle was bypassed with a lazy `require` inside a function: the edge
  stayed in the graph (two cases);
- an import was moved so that loading would not crash, and the cycle stayed;
- a Python script;
- one case was not understood.

The conclusion: when people say "fixed a circular dependency" they often mean
"stopped crashing at startup". The cycle in the graph lives on. The tool is
right here, and the title is imprecise.

### The same set with the new binary (score_version 4)

The verdict changed for exactly one pull request out of 81: gchq/Bailo#4507,
"Circular Dependency Changes". Old binary: minus 278 cycles and plus 361
points. New: zero and zero.

The authors' description: "Use type imports". 506 files, 3,787 lines added.
People placed `import type` by hand to get rid of the cycles. The new ascore
considers that those cycles were never there. The authors, in essence, fixed
the same thing we did: only in their own code, and not in the tool.

The total by the new binary: A is 23 up, 9 unchanged, 3 down, median +18. B
and C are unchanged.

### Set B is weaker

Picking by title is unreliable: under the word "refactor" lies anything. The
changes are small (from −107 to +270). The biggest disagreement:
pascalorg/editor#382, "arch: enforce layer boundaries". The cycles became 51
instead of 34, and the score fell by 107. Either the restructuring added
cycles, or we do not see something. Not examined.

To check that "a restructuring is visible" we need other material: known
large stories, not titles. That is the next entry.

## The night into 15 December 2026. Second calibration: known restructurings

### The owner's idea

The tool looks at trends. So it must be tested on known stories: there was a
tangle, people came and restructured. On the chart there must be a step up at
that spot.

Two conditions, set before the start. The restructuring is declared by the
authors themselves and is specifically about structure (not "rewrote in
TypeScript", not "made it faster"). The expectation is written down before the
measurement. The file with the expectations, `cases.md`, was closed with the
SHA-256 checksum `68be0ddaecb65b9a…` before the first point was computed.
Otherwise a story gets composed for any chart after the fact.

### Ten cases

Each is confirmed by a link to the authors' words. The measurement: the commit
before, the commit after, plus one point a month for half a year in both
directions. The new binary (score_version 4), the whole tree of the
repository.

| Project | What they did | Files in cycles | Score change | Verdict |
| --- | --- | --- | --- | --- |
| cornerstone3D #1433 | removed all cycles | 369 → 0 | +1,128 | matched |
| blocksuite #2689, #4214 | removed cycles in packages/blocks | 92 → 7 | +940 | matched |
| metamask-extension, epic #29736 | 16 months of removing cycles | 210 → 32 | +495 | matched |
| excalidraw #9285 | cut into packages | 157 → 141 | +191 | matched |
| playwright, 2020 | import rules between folders | 9 → 16 | +44 | matched |
| modeling-app #8440 | removed cycles with their own tool | 26 → 23 | +31 | matched |
| microsoft/TypeScript | namespaces into modules | 0 → 509 | −3,670 | matched the predicted fall |
| n8n #9325 | moved the config into a package | 57 → 57 | −4 | flat, as expected |
| grafana #117123 | removing cycles, work not finished | 867 → 889 | −1 | flat |
| xterm.js #5969 | no-cycle rule, fixed src/common | 2 → 0 | −203 | did not match |

Seven matched, one did not, two came out flat. We could not find opposite
cases in which the authors admit a worsening.

Thrown out: vscode (the restructuring is five weeks old, no window after),
Gutenberg and Kibana (no clear boundaries), small repositories.

### What shows as a step

A change bigger than any monthly swing in the half-year before and after:
TypeScript, excalidraw, metamask, cornerstone3D (barely: 1,128 against
1,093). In blocksuite the monthly noise reaches 1,059, and the step drowns in
it. The background in active projects is noisier than I thought.

### Finding one: TypeScript and the blind spot

The most famous restructuring on the list gave minus 3,670. Before it the
compiler was written with namespaces: files see each other without imports.
ascore reads only imports. It saw a tree without links and gave
`src/compiler` 10,000. After the move to modules the links became visible:
509 files in cycles.

The helper predicted this fall in advance and recorded it as a control case.
The number says nothing about TypeScript here. It says something about the
rule "a tree without imports has no known flaws and gets 10,000". The absence
of information was counted as the absence of problems.

### Finding two: depth penalises the breaking of cycles

In four of six cycle clean-ups the depth sub-metric fell by 0.15–0.31. After
the clean-up the dependency chain got longer: 14 → 27 in blocksuite, 18 → 26
in cornerstone3D, 43 → 65 in metamask, 14 → 22 in xterm.

The cause is the version 2 rule: a cycle group counts as one step of the
chain. A tangle of a hundred files shrinks to a point and shortens the chain.
The tangle was unravelled, the chain grew, the depth fell. Besides, the groups
for depth are counted over all edges, type-only ones included, so tangles that
the new binary no longer counts as cycles are shrunk too.

In xterm.js this outweighed everything else: the last cycles were removed, and
the score fell by 203. `ascore compare` with a margin of 25 points would have
failed such a pull request. A tool that does not let a cycle clean-up through
works against its own purpose.

The README knew of this price and said that acyclicity loses more than depth
gains. On the first cycle in a project that is so. On the last it is the
other way round.

### Experiment: three depth rules

An experimental binary was built with a switch. The "one step" rule (the
current one), "group = the number of its files" (as it was in version 1),
"group = the height of a balanced tree of its files". 81 pull requests and 10
restructurings were remeasured.

| Rule | xterm | cornerstone3D | blocksuite | metamask |
| --- | --- | --- | --- | --- |
| one step | −203 | +1,128 | +940 | +495 |
| tree height | −174 | +1,216 | +941 | +602 |
| number of files | −21 | +1,337 | +1,237 | +634 |

"Number of files" cures almost everything, but at the price that made us
abandon it in version 2: the chains come out at 300–1,700 steps against a free
twenty, and the sub-metric lies at zero for everyone and tells nothing
apart. No rule brought xterm into the plus.

On the set of 81 pull requests all three rules give almost the same: where
the cycles became fewer, the score did not fall once under any of them.

### Experiment: the formula without depth

A recount over the same sub-metrics, depth thrown out, its weight handed to
the others:

| Project | With depth | Without depth |
| --- | --- | --- |
| xterm.js | −203 | +101 |
| cornerstone3D | +1,128 | +1,485 |
| blocksuite | +940 | +1,385 |
| metamask | +495 | +721 |
| excalidraw | +191 | +212 |
| grafana | −1 | 0 |

Without depth no disagreements remain on the ten cases. All the cycle
clean-ups show more strongly.

The conclusion (mine, not a fact): depth is the only sub-metric that, on the
known improvements, went systematically against them. The literature gave
nothing for it either. Ten cases is few, but all of them lean one way.

### Finding three, awkward for yesterday's fix

Grafana and Bailo remove cycles by placing `import type`. Their tool, madge,
counts type imports as cycles, and people spend months on this. The old
ascore saw their work: plus 352 for Grafana. The new one does not: minus 1.

That is, yesterday's fix is right about running the program and debatable
about understanding the code. Two modules that know each other's types are not
connected at run time, and are connected in the reader's head. The
maintainers, judging by what they do, consider it a problem. Perhaps a
type-only cycle should cost less than a real one, but not zero. Pull request
25 is left as a draft.

### What the owner still has to decide

1. Depth: remove it from the formula, keep it in the report for reference.
2. Type-only cycles: zero, as in draft 25, or a partial weight.
3. A tree without edges: 10,000 or "not measured".

## 15 December 2026. The owner allowed changing the formula

### What they said

"Calibrate freely. We need to reflect reality." The three questions I had
left them overnight, they handed back to me.

### How I chose

I did not fit the formula to an answer. Ninety-two labelled cases are too few
to fit weights to. Fit them and you get a formula that knows those ninety-two
cases by heart. I asked a different question: which of the sub-metrics goes
against the labelled improvements.

For that, both sets were measured again, with the old binary and the new one,
with a full report for every tree: 184 trees, the file
`notes/calibration/formula/reports.jsonl`. From now on any formula is
computed from the table, with no further runs.

### The "remove one" check

From the formula, one sub-metric was removed at a time. I looked at three
things: how many pull requests from set A (a cycle removed) went up and down,
the same for set B (restructured), and the sign on the ten known
restructurings.

| Removed | A up/flat/down | B up/flat/down | What broke on the ten cases |
| --- | --- | --- | --- |
| nothing | 24/8/3 | 18/1/5 | xterm.js negative |
| acyclicity | 13/16/6 | 19/1/4 | four cycle clean-ups negative |
| modularity | 24/8/3 | 17/1/6 | nothing new |
| coupling | 24/8/3 | 19/1/4 | playwright negative |
| width (fan_out) | 24/8/3 | 15/3/6 | nothing new |
| depth | 26/8/1 | 19/1/4 | nothing, xterm.js turns positive |
| main sequence | 24/8/3 | 16/2/6 | nothing new |

Depth is the only sub-metric without which everything gets better at once.
Each of the others earns something: without it some set sags. So only depth
goes. In the report it stays as a reference with weight zero. Its eight
percent is handed to the others in proportion: 22, 17, 17, 13, 9, and 11
each for boundaries and dead code.

A caveat: in set B depth on its own rose more often than it fell (12 against
1). It is not meaningless. It breaks in one place: when a big tangle is
untangled, and the tangle counted as one step of the chain.

### Type-only cycles: half

Imports now come in three kinds: real, type-only marked (`import type`), and
type-only unmarked (the name is used only as a type, but written as an
ordinary import). A cycle through marked ones costs nothing. A cycle through
unmarked ones costs half of a real one.

The argument is not out of thin air. An unmarked type-only cycle does not
exist at run time, but it becomes real on the day someone calls the imported
name. Grafana and Bailo spend months so that there are none. A formula with
weight zero did not see their work. With any weight from a quarter to one it
does:

| Weight of an unmarked cycle | Grafana | xterm.js (without depth) | A up/flat/down |
| --- | --- | --- | --- |
| 0 | 0 | +101 | 25/9/1 |
| 0.25 | +98 | +166 | 26/8/1 |
| 0.5 | +196 | +232 | 26/8/1 |
| 1 | +392 | +362 | 26/8/1 |

Between a quarter and one the data do not choose: the signs are the same.
Half was taken as the middle. That is a decision, not a measurement, and the
article should call it that.

### A tree about which nothing is known

TypeScript before the move to modules: 658 files, of which 20 are connected
by imports. The formula scored those twenty and gave a high number for the
whole compiler. The rule "no edges, 10,000" did not even fire here: there
were sixteen edges.

The new rule: if fewer than half the files are connected by imports, there is
no number. The report holds `null`, the screen says "not measured". The
threshold comes from the data: of 184 trees, two fell below half, TypeScript
and one small control repository. The next value up is 52 percent.

What I did not do: a lower bound on the number of files. First commits of
three files still get a high number. To forbid measuring small trees would
mean driving away anyone who tries the tool on a toy project.

### What came out after all three changes (computed from the table)

Ten known restructurings: eight positive, n8n flat (as expected), TypeScript
"not measured" before the restructuring. No disagreements. Set A: 26 up, 8
flat, 1 down. Set B: 19, 1, 4. Control: all zeros.

The helper writes the code. After it I will check the binary against this
calculation.

### Check: the binary against the calculation

The helper made three changes in the branch of draft 25. I rebuilt the
binary and measured all 184 trees with it. The number matched the table
calculation in every tree: zero discrepancies.

The result with the new binary. Set A: 26 up, 8 flat, 1 down, median +28.
Set B: 19, 1, 4, median +9. Control: 22 flat, one tree not measured. Ten
restructurings: cornerstone3D +1,508, blocksuite +1,395, metamask +804,
xterm.js +240, excalidraw +214, grafana +201, playwright +125, modeling-app
+35, n8n −4, TypeScript not measured before the restructuring.

Grafana's work is now visible by more than the number. Files in real cycles
went up for them, 867 against 889: the project grew. But files in cycles
counting unmarked type-only imports fell by almost half: 1,610 against 889.
That is exactly what they did for eleven months.

What is left against the grain: five pull requests from A and B are
negative, the largest still pascalorg/editor#382 (−150), "enforce layer
boundaries" with a rise in the number of cycles. Not looked into.

Tests: the pinned numbers in eight fixtures changed, all downward, because
depth on small trees was one and pulled the number up. The test "the cycle
grows along the chain, and the number grows" lost its premise: without
depth the number in that case falls. The guard on files in cycles is kept.

### Charts of the ten restructurings

The owner asked for pictures: on the repositories used for calibration, the
step should be visible to the eye. For each one a chart by month was built: a
year before the restructuring, the restructuring itself, a year after. The
moment of the restructuring is marked with an orange line or band. The data
and SVG are in `notes/calibration/cleanup-charts/`.

The step at the restructuring against the largest monthly movement at any
other time:

| Project | Step | Largest other movement in a month |
| --- | --- | --- |
| cornerstone3D | +1,445 | under 300 |
| blocksuite | +1,370 over three months | 1,198 |
| metamask-extension | +806 over 16 months | 426 |
| xterm.js | +237 | 370 |
| grafana | +223 over 11 months | 163 |
| excalidraw | +210 | 322 |
| modeling-app | +98 | 827 |
| n8n | +12 | 132 |

For cornerstone3D the step stands two months later than the line. The commit
with the clean-up was made on 21 August 2024 in the branch of the second
version, and reached the main branch in October. The chart follows the main
branch and is right.

To be honest: to the eye the step is visible in four, cornerstone3D,
blocksuite, metamask and grafana. For xterm.js, excalidraw and modeling-app
it is there, but in the same two years there were larger movements. The
number sees a restructuring, but cannot tell it from other events without a
caption.

### The error the chart found

The playwright chart broke off in October 2020: after that, "not measured".
It turned out that in November 2020 the file
`utils/flakiness-dashboard/package.json` with an empty package name was added
to the repository. ascore turns the name of every package in the tree into an
alias, so that packages can find each other. The empty name became an alias
that fits any import. One file in a corner of the repository, and of 237
files four stayed connected, while 866 imports went to "not found".

The old rule would have given such a tree a high number, and no one would
have noticed. The rule "fewer than half connected, no number" turned a silent
error into a hole in the chart. A hole can be seen.

The fix is one line. The test first failed, then passed. On the 184
calibration trees the number did not change in any.

### Version 0.4.0 and charts in the documentation

The owner left the order of actions to me. It was done like this. In pull
request 25 the package version was raised to 0.4.0 and the draft was made
ready: the merge will cut a release. In pull request 24 the chart script got
a date window (`--since`, `--until`) and a restructuring mark (`--mark`),
four charts were redrawn with the 0.4.0 binary, a section "Does the number
see a clean-up?" with three charts was added, and a page
`docs/trends/clean-ups.md` with all ten, the flat ones included. Pull request
24 must be merged after 25.

A finding while redrawing: the Anthropic SDK has the largest step up, +1,709
in October 2023, and it is signed by the commit "fix(client): eliminate
circular imports". That clean-up was not on our lists. The tool found it
itself, by the shape of the chart.

The text about the two SDKs no longer has the excuse "this is the limit of
ascore". Now it has two numbers: 18 files in cycles at run time, and another
222 (68 more for OpenAI) in cycles through unmarked type-only imports.

### Release 0.4.0

On 15 December the owner ordered the merge. Pull request 25 was merged, and
release 0.4.0 came out with the fourth version of the formula. The released
macOS binary was downloaded, the checksum matched, the vuejs/core chart was
redrawn with it and matched the one in the repository byte for byte. After
that pull request 24 with the charts was merged. Task 21 is closed. Pull
request 26 is open: pins to 0.4.0.

## Pins to 0.4.0 merged

15 December 2026. The owner approved, and pull request 26 is merged into
main. The README, the example `examples/ascore-pr.yml` and `action.lock` now
point to 0.4.0. All eight checks before the merge were green, and the
project's own architecture check ran with the 0.4.0 binary.

## A second language: Python

15 December 2026. Branch `language-groundwork`, not merged. ascore reads `py`
and `pyi`.

The parser was chosen by measurement on the Python 3.12 standard library
(1,784 files, one thread): ruff_python_parser 162 ms, rustpython-parser 583
ms, tree-sitter-python 2,000 ms. rustpython rejected three valid files with
f-strings from 3.12. Ruff was taken, as a git dependency at tag 0.17.5:
newer tags need Rust 1.98. The macOS binary grew from 3.14 to 4.41 MB.

The formula did not change, but `score_version` was raised to 5: the README
promises to raise it when the number of any tree changes, and a tree with
Python files now counts them too. The TypeScript golden set holds at 5,890.
The new Python golden set of 20 files gives 5,328. The score of a tree
without Python files does not change; a tree that has them now counts them as
well.

The first numbers on live repositories, with tests excluded by default:
aiohttp 3,571 (69 files, 272 edges, 46 cycles, 23 files in cycles, 13
unresolved relative imports, all leading to Cython modules);
python-dependency-injector 8,109 (213 files, no cycles). The standard library
with tests, 1,783 files, is read in 55 ms: walk 6.9, parse 44.2, resolve 2.9,
score 1.4.

The field `counts.languages` was added to `--json`. From task 1 the field
`declares` and the rule about the package node were not done: Go and Java
need them.

### Review before the merge

The review of pull request 28 gave 13 findings, all with a reproduction.
Eight were fixed: `TYPE_CHECKING` under an alias (`import typing as t`); a
`package.json` made its folder a Python root; a submodule in another project
of a monorepo beat its own module; names with an underscore counted as
exports; `__all__ +=` lost exports; resolution with 400 `pyproject.toml`
files took 4.5 s and now takes 8 ms; `from . import x` led to `__init__.py`
even when `x` is not there; the formula version.

A finding on the way: all 46 cycles of aiohttp hang on one line,
`from . import __version__` in `http.py`. Without that edge there are zero cycles and
the score is 5,325 instead of 3,572. The edge is real: `__init__.py` defines
that name. For this `SourceFile` got the field `declares`, which task 1 had
asked for anyway.

Not fixed, and written into tasks: a stack overflow on an expression with
tens of thousands of nested parentheses (the ruff parser itself crashes),
files not in UTF-8, a `.pyi` next to a `.py`, edges to the `__init__.py` of
parent packages, and shared exclusions that hide Python packages named
`build`, `coverage`, `fixtures`.

## 15 December 2026. Calibration for Python: 84 pull requests

Task 29. The data is in `notes/calibration/python/`. Set A: 59 merged pull
requests whose title says a circular import is removed. Set C: 25 fixes to
documentation and tests. Each tree was read by three binaries: the ordinary
one, one without imports inside functions, one without empty `__init__.py`
files.

The formula did not change. Below is the calculation from the table and the
recommendations; the owner decides.

### Check of the data

The binaries were rebuilt from main and `nolazy.patch`. All 236 reports of
set A (59 pull requests, before and after, ordinary and without lazy
imports) matched `reports.jsonl`. Recomputing the number from the sub-metrics
matched the report in all 504 rows.

The score is empty for eight pull requests of A and two of C. The cause is
not boundaries and dead code: they are not measured in any of the 504
reports, and there are no settings for them. The cause is the rule "fewer
than half the files connected, no number". Who is not connected:

| Project | Connected | Main orphans |
| --- | --- | --- |
| saleor | 47 % | Django migrations, 1,116 of 1,190 |
| openedx | 47 % | 1,054 JS and TS files, 594 migrations |
| mypy | 38 % | typeshed stubs, 404 of 510 |
| executorch | 39 % | the repository root is itself the package `executorch`, imports are not found |
| spack, truenas | 16 and 15 % | the package root lies in a subfolder without `pyproject.toml`, imports are not found |

### Overall result

| Binary | A, score: up/flat/down | A, median and mean | A, cycles: fewer/same/more | C |
| --- | --- | --- | --- | --- |
| ordinary | 30/11/10 | +2, +143 | 24/27/8 | all zeros |
| without lazy imports | 33/9/9 | +5, +126 | 16/41/2 | all zeros |
| without empty `__init__.py` | 30/13/9 | +1, +140 | 24/27/8 | all zeros |

The control is clean, as with TypeScript. The signal is weaker: there the
median of set A was +28.

### Why cycles fell in only 24 cases of 59

The `cycles` counter in each tangle equals "edges minus files plus one". It
is the number of independent cycles, not the number of loops the author sees.

It rose in eight: sentry, saleor#16621, great_expectations#4251, pyro,
astropy, sage, astroid, backend.ai. In each the tangle stayed, and edges
inside it were added: a file was cut into parts, or several module imports
were written in place of one package import. In astropy ten edges of the
tangle were removed and sixteen added, so 1,024 became 1,030. Files in cycles
rose in four of the eight: sentry, saleor, great_expectations, astroid.
`compare` would have failed all eight.

It did not change in 27. The causes were determined from the edges and from
the import lines in the diffs:

| Cause | How many | Where |
| --- | --- | --- |
| the import was moved inside a function, the edge stayed or was not found | 8 | dask, mypy, angr, sglang, anaconda, tinygrad, executorch twice |
| the loop went through the `__init__.py` of a parent package, we have no such edge | 6 | patroni, mlx-audio, Qiskit, Kiln, sphinx-needs, rotki |
| the removed edge did not lie on a cycle in our graph | 4 | litellm, pytorch-lightning, prophet, openedx |
| the cycle is outside the tree or not through an import | 4 | zulip, Megatron-LM, flower, strawberry |
| the cycle stayed, the edges were rearranged | 3 | TransformerLens, Cirq, great_expectations#4256 |
| ascore did not find the package root | 2 | spack, truenas |

If edges to the `__init__.py` of parent packages are drawn in, all six cases
of the second row become visible. Over the whole set the counter then falls
in 30 cases and rises in 10.

### Decision 1. An import inside a function

Recommendation: an edge, but a cycle through it costs half, like an unmarked
type-only import in TypeScript.

Lazy edges are 5 percent: 14,781 of 298,922 in 56 repositories. They hold
three quarters of the files in cycles: 16,480 with them, 4,287 without. In
ten repositories of 51, without them there are no cycles at all.

- They cannot be thrown out. In 13 pull requests people removed cycles that
  the ordinary binary sees and the binary without lazy imports does not.
- To count them as full edges is also inexact. In five (dask, mypy, astropy,
  sage, great_expectations#4251) cycles fell only without the lazy edges.

| Price of a cycle through a lazy import | Acyclicity: up/flat/down | Number: up/flat/down | Shift of 10 points or more: up/down |
| --- | --- | --- | --- |
| full, as now | 27/27/5 | 30/11/10 | 18/4 |
| half | 32/23/4 | 32/9/10 | 23/3 |
| zero, no edge | 25/32/2 | 33/9/9 | 23/6 |

Half, as in TypeScript, is a decision, not a measurement: the weights 0.25,
0.5 and 0.75 give almost the same signs. Python scores will rise, median
+294, up to +1,161. The price: if `cycles` is counted only over top-level
imports, `compare` will falsely fail two pull requests instead of eight, but
it will also miss a new lazy cycle. Only the number will see it.

### Decision 2. The empty `__init__.py`

Recommendation: not a node. For this alone it is not worth raising the
formula version; change it together with decisions 1 and 3.

There are 2,655 such files, a median of 2.6 percent of a tree. 27 of them are
connected by imports. Of 13,741 orphans that is 19 percent: in airflow there
will be 96 orphans instead of 346. The number barely moves: median 0, from
−27 to +69. Pull requests not measured in A will be seven instead of eight,
in C one instead of two. This does not cure the empty scores; their causes
are in the table above.

### Decision 3. The main sequence

Recommendation: for Python remove the weight and keep it in the report as a
reference. For TypeScript leave it alone.

| | With it | Without it |
| --- | --- | --- |
| A, score: up/flat/down | 30/11/10 | 32/9/10 |
| A, mean | +143 | +161 |
| A with the half price of lazy cycles | 32/9/10 | 34/12/5 |
| C | all zeros | all zeros |

The sub-metric itself rose 16 times in set A and fell 23. Of the five that
have a weight, it alone goes down more often than up.

The argument from meaning is stronger. Abstractness is zero in 77 percent of
folders, 8,245 of 10,649. In excalidraw, xterm.js, playwright and n8n such
folders are from 38 to 57 percent. If abstractness in Python is set to zero
everywhere, the sub-metric barely changes: correlation 0.97. It measures not
the distance to the main sequence but the fact that someone depends on the
folder.

A caveat: the "remove one" check does not pass a verdict by itself. Without
modularity there are even fewer drops, 7 against 10, but modularity rose more
often than it fell (28 against 17). Without the weight, scores of single
repositories will shift from −351 to +473, median −20. In mixed trees the
calculation removed the sub-metric entirely, along with the TypeScript
folders.

### One line in aiohttp

Recommendation: do not change the formula, teach the report to name such a
line (task 15).

The tree from the task (69 files, 3,572) was not found among releases 3.9 and
3.10. On master, commit `dafa316b`, it is the same:
`from . import __version__` in `http.py` holds all 52 cycles and 25 files. Without the line
5,865 instead of 4,239. Of 1,626 points, 1,587 come from acyclicity, 40 from
coupling.

The case is rare. In 46 trees that have cycles and where the edge search is
feasible (the six biggest were skipped), one edge frees all the files in
three: aiohttp, haystack (3 files) and patroni (2 files). Half and more in
ten. Median 23 percent. The edge is real, and the steep start of the square root in
the formula was chosen on purpose. What costs a lot is not the line but the
fact that 25 files depend on each other in a circle. But it is also fixed by
one line, and the tool is obliged to say so.

### By the way

- The README says that `cycles` shows how many imports must be removed to
  reach an acyclic graph. That is wrong: aiohttp has 52 cycles, and the
  import is one. It is an upper bound.
- Edges to the `__init__.py` of parent packages explain six cases of 27. This
  is the next candidate in task 29.
- The resolver does not find the package root in executorch, spack and
  truenas.

### The owner agreed, the formula for Python is changed

All three decisions are in. `score_version` stays 5: version 5 has not been
released yet, and the last release, 0.4.0, counts by the fourth. The reports
in `notes/calibration/python/reports.jsonl` were taken before this change,
although the version number in them is the same.

- The import inside a function got its own kind of edge. A cycle through it
  enters only the second half of acyclicity, together with the unmarked
  type-only imports. The counters `cycles` and `files_in_cycles`, which
  `compare` watches, do not see it.
- An `__init__.py` without code is not in the graph.
- The weight of the main sequence is multiplied by the share of files that
  are not Python. In pure Python it is zero, in pure TypeScript the former 9
  percent.

With the new binary all 168 trees were measured again. The score matched the
table calculation in each. On the way an error was found in my calculation:
in mixed trees it did not count cycles through TypeScript type-only imports.
Two rows in the tables above are corrected.

| | Was | Now |
| --- | --- | --- |
| A, score: up/flat/down | 30/11/10 | 37/10/5 |
| A, median and mean | +2, +143 | +6, +153 |
| A, shift of 10 points or more: up/down | 18/4 | 24/2 |
| A, cycles: fewer/same/more | 24/27/8 | 16/41/2 |
| A and C, number not measured | 8 and 2 | 7 and 1 |
| C | all zeros | all zeros |

Falling are strawberry (−59), astroid (−47), patroni (−5), backend.ai (−3)
and pyro (−1). By the growth of cycles `compare` would fail two pull
requests, great_expectations#4256 and Cirq, instead of eight. The level of
scores shifted from −347 to +1,131, median +359.

The Python golden set was 5,328 and is now 6,078. The TypeScript golden set
holds at 5,890.

### What the review found

Empty `__init__.py` files were first thrown out before the imports were
parsed. So `from app import plugins` with an empty `app/plugins/__init__.py`
went to `app/__init__.py` and drew a cycle that is not there. In a repository
with several projects an import could go to a same-named package of a
neighbour. Now the empty files are visible at parse time, and there are no
edges to them and no node for them.

The calibration build `noinit` dropped files just as early. The calculation
from its reports matched the binary because both were wrong. The check that
catches this: the number of external and unfound imports must match the
ordinary binary. Before the fix it differed in 36 and in 8 trees of 168,
after the fix it differs nowhere.

On the score this had almost no effect: three trees of 153 moved, airflow by
+6 and +7, posthog by −1. In the table above the figures are already after
the fix, and one row changed: it was 36/11/5, it is now 37/10/5.

One more variant was tried: in mixed trees, leave the Python folders out of
the mean of the main sequence. 82 trees move, by 136 points at most, and the
signs in set A are no better: 34/13/5. Left as it is, and the README says
so.

## 16 December 2026. Python: parent packages, package roots, stubs

The rest of task 29. The same 84 pull requests, 168 trees. Below are the
numbers and the recommendations. The owner decides.

The baseline was taken again with the binary from main (`cca87dd`): A
37/10/5, median +6, cycles fewer/same/more 16/41/2, not measured 7; C all
zeros, not measured 1. All 168 reports matched the previous re-measurement.

The variants are built into one trial binary and switched on by environment
variables: `notes/calibration/python/parents-roots-stubs.patch`. With the
switches off it gives the same 168 reports as main.

### 1. Parent packages

Recommendation: an edge that takes part only in the search for cycles. If the
importer itself lies inside a package, there is no edge to that package's
`__init__.py`.

| Edge to the parent's `__init__.py` | A, score: up/flat/down | A, median and mean | A, 10 points or more: up/down | A, cycles: fewer/same/more |
| --- | --- | --- | --- | --- |
| none, as now | 37/10/5 | +6, +153 | 24/2 | 16/41/2 |
| for cycles only | 40/7/5 | +22, +167 | 30/2 | 27/28/4 |
| for cycles only, at half price, like a lazy one | 37/9/6 | +6, +139 | 24/3 | 16/41/2 |
| full | 37/8/8 | +22, +155 | 28/3 | 27/28/4 |
| for cycles only, importers from inside too | 34/10/8 | +4.5, +92 | 18/3 | 24/21/14 |
| full, importers from inside too | 31/12/10 | +2, +69 | 18/3 | 24/21/14 |

Set C is all zeros in every variant. All six hidden cycles show up in both
the "full" and the "for cycles only" variants: patroni 1 → 0, sphinx-needs
26 → 0, mlx-audio 13 → 9, Kiln 27 → 18, Qiskit 216 → 213, rotki 28 → 26.

What the full edge does to the rest (51 repositories, median shift): 13
percent more edges, 287,192 → 324,146; modularity −0.024, coupling −0.021,
fan_out −0.005; score −211, down to −1,853. The edge for cycles only leaves
these three sub-metrics alone: score −82, down to −1,045, and 35 of the 51
repositories moved. The full edge also punishes small things. In sage,
`rings/__init__.py` and `categories/__init__.py` appeared, one line of
import in each, and 1,588 edges at once came to them. The score fell by 91,
though there were fewer cycles. With the edge for cycles only, it rose by
14, as it does now.

An importer gets no edge from inside, because the `__init__.py` of its
package has already started by then. If such edges are drawn too, every
`__init__.py` that collects names from its own modules becomes a cycle:
31,963 cycles instead of 13,077, and in 14 of 59 pull requests with cycles
the count grows.

The cost: `compare` would fail four pull requests on cycle growth instead of
two. To great_expectations and Cirq are added nautobot (49 → 50) and pyro
(333 → 335), and in great_expectations the one that grows is now not #4256
but #4251 (1,268 → 1,270).

A remark on dead code: in the 84 "before" trees there are 6,377 non-empty
`__init__.py`, and 2,994 of them nobody imports by name. When `entries` are
set, they count as unreachable, though they run together with any of their
modules. If the edge is accepted, reachability must take it into account,
and for importers from inside as well.

### 2. Package roots

Recommendation: two rules, both without guessing.

- **Linked folder.** In executorch `src/executorch/exir` is a symbolic link
  to `exir`. The walk does not follow links, and rightly, but when an import
  is resolved the link must be expanded. A link may lead inside another link.
- **A package that names itself.** The root is the folder above the topmost
  directory with an `__init__.py`. It is accepted if at least one file of
  the package imports its own submodule by full name and that submodule is
  found. It works only for imports of this name from files of this package,
  and only when the known roots gave nothing.

| | Files connected: was → now | Score before and after the pull request |
| --- | --- | --- |
| executorch#24799 | 1,139 → 2,582 of 2,803 | 7,212 and 7,212 |
| executorch#24802 | 1,139 → 2,584 of 2,805 | 7,213 and 7,213 |
| truenas | 47 → 199 of 299 | 6,644 and 6,865, cycles 2 → 0 |
| spack | 126 → 341 of 779 | not measured |

In spack there are 1,974 edges instead of 138, but 454 of the 779 files are
teaching packages in `var/spack/test_repos`, and still fewer than half are
connected. With `--exclude 'var/'` 314 of 325 are connected, and there is a score.

The edges changed in 13 more of the 84 "before" trees:

| Tree | Edges | Why |
| --- | --- | --- |
| flower#8320 | 1,179 + 1,532 | `framework/py/flwr`, the root `framework/py` was not found |
| mypy, both | 1,295 + 179, 1,858 + 278 | typeshed stubs refer to each other; both scores appeared |
| airflow#78792 | 13,892 + 288 | links to shared packages in `shared/` |
| sglang, openedx, posthog, rotki, backend.ai, flower#6011, pytorch-lightning#22288 | from +3 to +32 | internal packages in `tools/`, `scripts/`, `stubs/`, `examples/` |
| litellm, both | −1 | `litellm/proxy/enterprise` is a link to a folder with an empty `__init__.py`; before, the import went to `litellm/proxy/__init__.py` |

Rejected: any name from its own root (`coreml/logging.py` instead of the
standard `logging`, `types.py` instead of `types`); all such roots for all
files (in litellm 886 new edges, false in the sample looked at: a foreign
`types` and `openai` are found in a neighbouring folder); a proven root for
all files, not only its own. The last variant measures spack without
exclusions (5,816 and 5,817), but without a ban on `.pyi` it leads the code
of mypy into the typeshed stubs, and with the ban both mypy trees are again
without a score. And it draws edges from the flower examples to flower
itself, 607 of them.

### 3. The stub `b.pyi` next to `b.py`

Recommendation: not a graph file, like an empty `__init__.py`. A stub with no
module next to it stays a file: behind it there is usually compiled code.

Such stubs are few, from one to eleven in 17 of the 84 trees. The signs in A
and C do not change, the score moves in three repositories of 51, by −16 at
most. When `entries` are set the difference is plain: in jax there are 67
unused names instead of 429, 15 unreachable files instead of 18, the
dead-code sub-metric is 0.92 instead of 0.69. An edge from a module to its
stub fixes reachability, but the 429 names stay.

### All together

| | Now | Recommendation | The same with the full edge |
| --- | --- | --- | --- |
| A, score: up/flat/down | 37/10/5 | 43/8/5 | 40/9/8 |
| A, median and mean | +6, +153 | +18.5, +159 | +20, +147 |
| A, 10 points or more: up/down | 24/2 | 32/2 | 30/3 |
| A, cycles: fewer/same/more | 16/41/2 | 30/25/4 | 30/25/4 |
| A and C, score not measured | 7 and 1 | 3 and 0 | 2 and 0 |
| C | all zeros | all zeros | all zeros |

Both saleor trees (Django migrations) and spack stay without a score. These
fall: strawberry (−59), astroid (−47), great_expectations#4251 (−7),
backend.ai (−3) and pyro (−1). The biggest fall in level is flower#8320,
9,389 → 7,499: before, its main package was almost invisible. The trial
binary did not move the golden sets: TypeScript 5,890, Python 6,078. The
edges of files that are not Python matched in all 168 trees.

### Cross-check of the edges

A separate script, `notes/calibration/python/check_edges.py`, reads imports
with the `ast` module of Python itself, finds files with its own code and
compares the edges with the trial binary. All 734,439 explicit edges and
176,911 edges to parents matched, except two extra edges in the script: it
sees a package in the excluded tests folder, and ascore does not. Python 3
could not parse 26 files, so their edges are not checked. The cycles were
counted again with another algorithm and matched in all 168 trees.

The cross-check paid for itself: the first trial binary expanded only one
link and lost 44 edges in executorch. The counters did not show it.

### The owner agreed, the rules are in

All three recommendations are in, and reachability too: an `__init__.py`
around a reachable file is reachable as well. `score_version` stays 5, there
has been no release yet.

All 168 reports of the working binary matched the trial one, the edges too.
The separate cross-check through `ast` gave the same two differences, both on
the side of the script. The existing tests passed without changes, the golden
sets are in place: 5,890 and 6,078.

Reachability was checked on four trees where `entries` are all the `.py`
files except `__init__.py`. There are fewer unreachable files: airflow 1,450
→ 1,119, jax 42 → 16, synapse 23 → 18, Qiskit 15 → 2. Stubs are included.

On posthog, which is 20 thousand files, the path search takes about 110 ms
instead of 75. The whole run is about half a second, as it was.

### What the review found

Ten mistakes, all reproduced on small trees and fixed, each with a test.

- A package named like a standard module, for example `logging`, took an
  import of the library for self-naming and got a false cycle. Now such
  names do not prove a root, except in stubs. The list of names is taken
  from ruff (`ruff_python_stdlib`). An import that finds only itself is not
  proof either.
- A file that came into a package through a link was counted as foreign to
  that package.
- Stubs got edges to parent packages, though they do not run.
- An import of an excluded, compiled or unfound module gave no edges to the
  parents, though Python runs them.
- A root that is itself a link was not found.
- A module with `lazy_loader.attach_stub` lost the imports of its stub. Now
  they are its lazy imports.
- A file in a cycle made only of edges to parents was not counted as connected,
  and acyclicity could fall to zero.
- Tests inside a package that names itself were not counted as use.
- An `__init__.py` above a folder with no `__init__.py`, and an `__init__.py`
  at the root of the tree, were counted as unreachable.

The re-measurement: the summary for A and C is the same, 43/8/5, median
+18.5, cycles 30/25/4, C all zeros. Among the "before" trees the score moved
in six, by 27 at most (truenas, 6,582 → 6,609: 18 new edges from the
`alembic` folder with no `__init__.py`). In sage#43262 there are 23 cycles
instead of 25, in mypy#22548 147 instead of 168: stubs had held them up. In
Qiskit no unreachable `__init__.py` is left, there were 2.

The cross-check through `ast` with the same rules: 734,475 explicit edges and
177,033 edges to parents, no differences. The path search on posthog takes
about 95 ms.

### The second review

Ten more findings, all fixed, with tests.

- An unfound import (`email.mime`, `google.protobuf`) could give an edge to
  a package of the same name in a neighbouring project. Now the names of the
  standard library are skipped, and the root must belong to the importer's
  project.
- A folder named like a third-party library proved a root by a foreign
  import. Now the submodule found must hold the name that the import takes
  from it. A gap remains: `import openai.types` with no name, with a local
  `openai/types.py`, still passes as proof.
- One stub lifted the protection of standard library names from the whole
  package.
- A package below a directory with no `__init__.py` was not found under
  `src`, and an import with extra dots was looked for from the root of the
  tree.
- Links: a link to a folder above itself hid cycles, a link inside a root
  that is a link was not found, the packages around a file behind a link
  were counted as unreachable, a package that names itself did not recognise
  the files behind a link.
- `attach_stub` under `try` or `if` went unnoticed.

The summary for A and C did not change. Sage gained about 250 edges to
parents: its modules are in Cython, and there is no `src/sage/__init__.py`.
The cross-check through `ast`: 734,475 explicit edges and 178,125 edges to
parents, no differences.

The third review found one mistake: a link inside a tests folder put working
code into a foreign package and hid a cycle. Such links are now dropped, as
is `pyproject.toml` in tests folders. All 168 reports stayed as they were.

## 16 December 2026. Python: five known restructurings on the monthly chart

The rules for Python are ready (pull request 35). What is left is to see
whether a big restructuring is visible to the eye, as was done for
TypeScript. The repositories were chosen by pull request titles, before any
measuring. The expectations were written down before measuring too. The
window: a year before and a year after.

| Project | What they did | When | Expectation |
| --- | --- | --- | --- |
| python/mypy | untangled a cycle of 47 modules, #7397 | 27 August 2019 | up |
| PrefectHQ/prefect | removed many circular imports, #17003 and #17031 | 6–7 February 2025 | up |
| zulip/zulip | cut `zerver/lib/actions.py` into modules, #21770 | 15 April 2022 | up |
| home-assistant/core | removed cycles in the core integrations, #111875 | 1 March 2024 | up, a little |
| langchain-ai/langchain | moved `langchain_core` into a separate package, #13577 | 20 November 2023 | flat |

This is how it came out. The first number is the pull request itself against
the commit before it, the second is the month on the chart.

| Project | Expectation | The pull request itself | Month | Largest other move |
| --- | --- | --- | --- | --- |
| mypy | up | +525 | +1,314 | +246 |
| prefect | up | +108 and −2 | +325 | +513 |
| zulip | up | −91 | −87 | −532 |
| home-assistant | up, a little | +4 | −205 | +67 |
| langchain | flat | +89 | +405 | −3,186 |

Three expectations out of five came true. All three restructurings that
removed cycles raised the score, but in Home Assistant it is four points,
and another change in the same month took away 151. I did not guess zulip:
the file was cut, the cycles stayed at 821 as they were, and the links
between files grew. ascore does not measure the size of a file. I did not
guess langchain either.

In mypy the step was made of two events: on 21 August the mypyc repository
was merged in (+821), on the 27th the cycle was untangled (+525). The label
on the chart names the first.

The other steps were traced back to the commit. There are no ascore
errors behind them. Home Assistant lost 151 points on 17 March 2024
because a call through `hass.components.cloud` was replaced by an import
inside a function: the dependency was there, but it could not be seen. In
zulip the frontend tests moved to `web/tests` and stopped counting as code.
In prefect, in spring 2024, a layer for pydantic 2 appeared and was
rewritten.

### Task 33: nesting and encodings

The README promised that parsing fails on nesting in the tens of thousands.
In fact 1,900 brackets were enough, because the worker thread has a 2 MB
stack. Now all the work runs in threads with a 256 MB stack. The system
gives memory only for what the thread has touched. The limit is now about
220 thousand nested calls and 2.8 million terms. Python itself refuses a
file at the two hundredth bracket.

A Python file not in UTF-8 used to be read as empty. Now it is read in the
encoding declared in the first two lines (`encoding_rs`). If none is
declared or it is unknown, the foreign bytes are replaced and the imports
stay. Just replacing the bytes was not enough: in Shift-JIS the second byte
of a character can be a backslash, it ate the closing quote, and the
imports below were lost. The review found this. For TypeScript the rule is
as before, so that its numbers do not move.

All 168 reports stayed as they were, and so did the time on posthog: 510 and
513 ms.

### Task 31: exclusions hid packages of another language

The exclusion lists of all the languages lay in one heap. Names that in
JavaScript mean a build or tests (`build`, `dist`, `out`, `coverage`,
`cypress`, `playwright`) hid Python packages too. In three projects ascore
did not see the project itself: playwright-python had 14 files and now has
115, coveragepy 23 and 68, pypa/build 2 and 12. All three used to get "not
measured".

Now these names act only on JavaScript and TypeScript files. Of the Python
builds, `build/lib`, `build/lib.*` and `build/bdist.*` are excluded: that is
where setuptools puts copies. `test`, `tests`, `fixtures` and `vendor` stay
shared, so `django/test` still counts as tests. A test holds the rule: a
shared pattern either names the extension of its language or stands in the
agreed list.

All 168 trees of the Python calibration were measured again. In 154 the
report is the same. Fourteen changed: sentry, jax, sage and truenas. The
score moved in sage, by 40–41, and in sentry, by 1; the cycles did not
change anywhere. The summary is the same: A 43/8/5, median +18.5, C all
zeros.

`score_version` became 6, although the formula is the same: some trees have
a different number, and the README promises a new version in that case. The
TypeScript numbers did not move.

The cost: the build directories now have to be walked, and the paths checked
once more. On vscode, which is 10,409 files, the walk takes 62 ms instead of
53, and the whole run about 310.

## 16 December 2026. Findings: what to fix and what it costs (task 15)

Until now ascore gave a score and did not say how to raise it. Now there is
the command `ascore findings`. The formula did not change, `score_version`
stays 6.

For a cycle one needs a set of imports without which it falls apart. Finding
the exact smallest set takes too long, so the approximate algorithm of Eades,
Lin and Smyth from the `petgraph` library is used. After it, everything
superfluous is thrown out of the set. The price of each step is a real
re-scoring of the graph without those imports.

| Project | Files | Cycles | Biggest group | Imports to remove in it | Time of the command |
| --- | --- | --- | --- | --- | --- |
| django | 791 | 142 | 40 files | 13 | 0.1 s |
| sentry | 12,854 | 461 | 111 files | 50 | 4–6 s |
| vscode | 10,417 | 68 | 13 files | 9 | 6–8 s |

The check: a separate script struck exactly the named imports out of a copy
of django, and the copy was scored again. Four cycles, one at a time: the
promise was +181.6, +53.6, +21.2 and +16.6, the result +182, +54, +21 and
+16. If all the imports of the list are removed, no cycles are left, neither
ordinary nor deferred.

A mistake on the way: the advice to write `import type` was first scored as
if the import were deleted. The link stays, though, and the price is
different. Fixed, and there is a test for it. The test itself found another
mistake: when a name stops being exported, the denominator of the dead-code
formula shrinks too.

In vscode, `import type` is in fact written into five groups. The promise
was from +10 to +60, the result from +10 to +58. The difference is that
deferred cycles are scored from the moment the ordinary ones are already
removed.

The `--json` reports on django, sentry, vscode and zulip matched the earlier
build to the byte.

The review found five mistakes, all fixed. The line number was counted from
the start of the file for every import: on a file of 8 MB with 8,000 calls of
`require` an ordinary run took 4.7 seconds of processor time instead of 0.02.
On ordinary repositories this could not be seen. Also, the command fell over
on a Python tree where an import is required for its own target and deferred
for a package on the way.

### The second half: what the pull request added

`ascore compare <base> <head> --findings` shows only what the base did not
have. The formula and `score_version` are as before.

What counts as new is not the cycle but the import. A group of files grows
and merges with its neighbour, and whole groups cannot be compared. If the
import was not in the base and in the branch it lies on a loop, that import
is named. With no named imports there are no new loops, and the old ones
stay as they were. An import that used to stand inside a function and now
runs at load is new too.

The check on other projects' history: 115 pairs of commits from django,
zulip, prefect and Home Assistant, between neighbours from 25 to 150 merges
apart. In 70 pairs new cycles were found, ordinary or deferred. A separate
script struck out the named imports, and the comparison was run again. No new
cycles were left in all 70. The check refused because of cycles four times,
and each time the guilty import was named.

| Project | Pairs | With new cycles | Clean after the fix |
| --- | --- | --- | --- |
| django | 30 | 14 | 14 |
| zulip | 30 | 18 | 18 |
| prefect | 30 | 22 | 22 |
| Home Assistant | 25 | 16 | 16 |

The limit: a file is recognised by its path. If a file from a cycle has
moved, the cycle will be called new.

The ordinary report on django, zulip and prefect matched release 0.6.1, the
time too.

The review found mistakes that the check on history did not see: it looked
at whether the loop had gone, not at whether the right import was named. A
new `__init__.py` laid the blame on an old import that it now starts. An
import that stood inside a function in the base was scored as if it would be
removed altogether: the promise was +3,812 points instead of 1,727. A
deferred import inside an old ordinary cycle was called a finding, though it
costs nothing. And a line break inside a module name could write its own
command into the GitHub log. All fixed, and each has a test.

## 17 December 2026. Files where two modules live: the idea was not confirmed (task 51)

The idea was this. Some files take only dates from `utils.ts`, others only
money, and these groups do not overlap. So under one name lie two modules,
and `ascore findings` could point it out. The rule, the definition of truth,
the expectations and the threshold were written down before measuring:
`notes/calibration/split-files/protocol.md`.

The truth was taken from two places. The first: 218 pull requests where the
title speaks of a split; the split was confirmed in 113. The second: known
repositories a year apart, 779 trees and 180 repositories, in which 589
files were split in the year. The repositories were divided in half: the
rules were tuned on the first half, and the second was opened once.

There is one question: how many times more often is a named file split than
one of the same size that was not named.

| | Strict rule | Soft rule | Threshold |
| --- | --- | --- | --- |
| Year, first half | 0.89 | 0.93 | |
| Year, second half | 1.41 | 1.84 | 1.5 |
| Pull requests, first half | 0.85 | 8.73 | |
| Pull requests, second half | 0.57 | 0.88 | |
| Blind judge: mixed among the named | 2 of 30 | 5 of 30 | 15 of 30 |

The strict rule: the groups are not linked at all. The soft rule: they are
linked weakly, and the split is sought by the ready-made Louvain method. The
best of 60 strict variants gave 1.53 on the first half and 1.02 on the
second, that is, it was overfitted.

The soft rule passed the threshold on the second half. On the first it did
not. On the pull requests the halves disagree too: 8.73 and 0.88, and the
first number stands on 32 splits. The judge did not confirm the threshold.
The conclusion: there is a weak signal, but people cannot be advised by it.
No finding is made.

Three more observations.

- The plain count of declarations in a file predicts a split better than the
  strict groups everywhere, and better than the soft ones in three
  measurements of four.
- The groups do not show where to cut either. The agreement of the soft cut
  with the real one is 0.17 and 0.27 by halves, and if one cuts simply by
  the order of lines, 0.17 and 0.17. One means complete agreement.
- The importers know almost nothing about where the border runs: their
  agreement is about zero. The links inside the file know a little.

What went wrong. The first definition of a split counted the move of a whole
file if one name such as `Args` happened to be found elsewhere; fixed after
reading twenty examples. The judge was to be GPT, but Codex would not start
after an update, and 120 files were read by Claude Sonnet, not knowing which
of them were named. The judge is strict: it counted 8 of 120 as mixed.

Two expectations of five came true: the rule finds fewer than 30 % of the
split files and names more than 3 % of the fitting ones (19 %). Two did not
come true. The border was guessed at 0.07 and 0.20 by halves instead of 0.3,
though for TypeScript on the second half it came out at 0.43. And the named
ones are not split one and a half to two times more often. About Python,
which was to come out worse, the halves do not agree.

The examples are kept for other tasks: 713 real splits, where one can see
which name moved into which file, lie in
`notes/calibration/split-files/splits.jsonl`. Both halves of the
repositories are already opened, so a new rule about splits needs new ones
to be checked.

The review found sixteen remarks. Two concerned this entry: it lacked the
number 8.73, and about the border it said "not better than chance". Also 19
of the 713 splits turned out to be moves, and in Python a string or a local
variable with the name of a top-level name counts as a link. Without the
moves the numbers are the same to within 0.04, on TypeScript alone the
halves disagree too, and the conclusion is as before.

## 17 December 2026. Before reading Rust: the parser, and what counts as an import (task 5)

Nothing in ascore has changed yet. Two things were measured first.

### The parser

Three parsers read the same files: ruff, rust-analyzer, tokio and bevy, 6,481
files and 82 MB. The time is the best of three runs on eight threads, without
reading from disk. All three were built with the compiler that ascore uses,
so `ra_ap_syntax` is version 0.0.349: the newest one asks for Rust 1.98.

| Parser | ruff | rust-analyzer | tokio | bevy | Added to the binary |
| --- | --- | --- | --- | --- | --- |
| `syn` 3.0.10 | 204 ms | 120 ms | 48 ms | 186 ms | 0.46 MB |
| `tree-sitter-rust` 0.24.2 | 323 ms | 223 ms | 74 ms | 319 ms | 1.21 MB |
| `ra_ap_syntax` 0.0.349 | 186 ms | 109 ms | 38 ms | 173 ms | 0.31 MB |

On ruff, tokio and bevy the three found the same number of `use` and `mod`
declarations. `syn` rejected no file there, tree-sitter reported errors in 32.
In rust-analyzer `syn` rejected 263 files, most of them the parser's own test
data. `syn` gives up a whole file at the first error; the other two go on.

The choice is `syn`. It is a little slower than `ra_ap_syntax`, but its
interface is stable and it does not ask for a new compiler with each release.
It can also read declarations inside a macro call, and tokio keeps many
modules there (`cfg_rt! { mod x; }`).

### What counts as an import

A prototype outside the repository built the graph of files for seven
repositories. The share of files that lie on an import cycle, by definition:

| Repository | Files | `use`, with `mod` as an import | `use` alone | `use` and paths in code, followed through `pub use` |
| --- | --- | --- | --- | --- |
| ascore | 16 | 18 % | 0 % | 18 % |
| ripgrep | 81 | 43 % | 39 % | 40 % |
| cargo | 304 | 71 % | 56 % | 65 % |
| tokio | 459 | 75 % | 63 % | 49 % |
| ruff | 1,894 | 87 % | 47 % | 70 % |
| bevy | 1,389 | 73 % | 62 % | 60 % |
| rust-analyzer | 852 | 85 % | 35 % | 74 % |

The last two columns do not count `mod`. The prototype skips test modules and
leaves out the paths inside macro calls.

Cycles between the files of one crate are ordinary in Rust under every
definition: the compiler allows them, and nothing runs at load. Cycles between
crates are forbidden by Cargo. So the cycle count, the best-founded part of
the score elsewhere, may say little about Rust. Whether it does must be shown
on pull requests before Rust is called supported.

## 17 December 2026. Rust is read, and 124 pull requests measured (task 5)

The reader is `src/lang/rust.rs`. `mod` is not an import, and a path through
`pub use` is followed to the file that declares the item.

There was no independent reference for the edges: rust-analyzer could not be
downloaded in that session. The reader was compared with the prototype, written
apart from it but by the same author. The comparison found three mistakes in
the reader. A name met twice on one path was lost. Private imports were seen
through `pub use a::*`. A module that only passes on a library's item got no
edge. Paths in `quote!` were counted too, though they belong to the generated
code. After the fixes the reader had 96 to 99.5 % of the prototype's edges. The
remaining differences were sampled before the last fix, not read in full. An old test caught
one more thing: the new language had changed how Python follows symbolic links.

The conditions were written before the measurement:
`notes/calibration/rust/protocol.md`. Set A is 111 pull requests chosen by
title, 92 of them measured, from 70 repositories. Set C is 45 about
documentation, 32 measured.

| Condition | Needed | Got | |
| --- | --- | --- | --- |
| A, acyclicity rises | at least 50 % | 79 of 92, 86 % | met |
| A, acyclicity falls | at most 10 % | 4 of 92, 4 % | met |
| A, score rises against falls | at least 3 to 1 | 76 to 6 | met |
| C, largest move of the score | at most 25 points | 6 points | met |
| C, score stays the same | at least 90 % | 28 of 32, 88 % | not met, by one |

The last condition failed by the letter. The edges of the four were read. All
four changed code or its imports: salvo added an example, iced changed what it
re-exports, ctru-rs removed an example, and gpui-kit changed the configuration
of its web site. The titles let them in; the score did what it should.

In A the median is +38 points and the mean +122. In Python acyclicity rose in
32 of 59.

A caution about set A. People who clean up after a tool that reports cycles
remove just what ascore counts. One such tool, deslop-please, is named in the
descriptions of 15 of the 92 pull requests. Without them 77 are left, from 61
repositories: acyclicity rose in 65 and fell in 3, the score rose in 66 and
fell in 5. The result holds. Other tools were not searched for. Many of the
repositories are small and recent, and all were chosen by title.

These are the numbers of the fifth run. The first used the reader as it was
before the code review, which found fifteen mistakes. The worst was an endless
loop on a file that declares a missing module of its own name. Test modules in
files of their own had counted as production code, and a macro called through
`crate::` had led to `lib.rs` and not to the file that defines it. The first run
gave nearly the same: acyclicity 79 up and 4 down of 92, the score 77 up and 7
down, and 29 of 33 unmoved in C. One pull request of C dropped out, because
without its test files it has fewer than 20. The edges of the four that moved
were read after the first run. The same four moved in the later ones.

A second review of the corrected reader found sixteen more. A file declared
twice, once for tests and once not, had vanished from the graph. A package of
the repository called `core` had taken every `use core::fmt` of the others,
because nothing checked who depends on it. Fifteen were fixed and the numbers
measured again: 76 up and 6 down where the second run had 75 and 6. The
sixteenth is in `docs/languages.md` as a limit: when a module and a function
share a name, the edge goes to the module.

`score_version` is 7, because a tree with Rust files beside other languages
gets another number.

Tools that do something like ascore are now listed in `similar-tools.md`.

## 17 December 2026. An empty `__init__.py` above a package hid its imports (issue 67)

ascore takes a directory as a source root when a package in it imports itself
by its own name. To find that package it climbed to the topmost directory with
an `__init__.py` and asked only that one. In PaddlePaddle/Paddle the tree is
`python/__init__.py` (comments only) above `python/paddle`, so the climb ended at
`python`, no file said `import python`, and `python/paddle` was never asked.
Every `import paddle.x` was read as an outside library.

Now each package on the way up is asked, from the innermost out. The outermost
one is asked as before. One below it is asked only when every `__init__.py`
above it holds no code and no code in the tree imports a package above it by
name (an import under `TYPE_CHECKING` does not count: Paddle has a stray
`from python.paddle...` there). The exception for stubs that carry the name of a
standard library module applies to the outermost package only.

The first version asked every package and was too wide. A wrapper such as
`app/integrations/celery/`, named like an installed library, and a stub package
`libstubs/email/` were read as roots, and their imports of `celery` and `email`
became edges. Both are tests now. A wrapper in a tree that never imports its
outer package cannot be told apart and is read as a root.

Paddle at commit 8bbf96fe9c, which removed that `__init__.py`, and at its
parent. Before the fix the parent had 2456 edges and the score 7600, the commit
5783 edges and 3350. After the fix both trees have 5783 edges and 3350.

I measured the head commit of each pull request in the Python calibration set:
83 trees of 84 (one could not be fetched because it needs git-lfs), of which 80
have a score in both builds. One moved: rotki, by 32 points. The other 79 kept
their number.

`score_version` is 8.

## 18 December 2026. Go (issue 4)

ascore reads Go. A node is a file, and an import of a package is an edge to
every scanned file of that package. Uses inside one package need no import and
are not seen. Module paths come from the `go.mod` files of the tree. The parser
is `tree-sitter-go`; the release binary grew from 5.5 MB to 6.2 MB. Kubernetes,
8,079 files, is read in about a second.

The Go compiler refuses import cycles, so the question asked of Python and
Rust could not be asked. The conditions were written before the measurement:
`notes/calibration/go/protocol.md`. Set A is 117 pull requests whose title says
a dependency between packages is removed, 86 measured. Set C is 45 about
documentation, 42 measured.

| Condition | Needed | Got | |
| --- | --- | --- | --- |
| C, largest move of the score | at most 25 points | 0 points | met |
| C, score stays the same | at least 9 of 10 | 42 of 42 | met |
| A, score rises against falls | at least 2 to 1 | 51 to 17 | met |
| A, score moves | at least half | 68 of 86, 79 % | met |
| A, fan-out or coupling improves | at least half | 65 of 86, 76 % | met |

The signal in A is weak beside Rust, where the score rose in 76 of 92. Most of
these pull requests remove one import in a large graph. The pull requests
where the score fell mostly make a new package or move a file, and the new
node brings edges of its own. That is a reading, not a test.

These are the numbers of the fifth run. In the first, sixteen trees got no
score, twelve of them without one edge. Most were commits from 2014 to 2018,
before Go modules, with no `go.mod`; moby and docker/cli keep their module in
`vendor.mod`. A chart of a Go repository would have been empty before 2019.
Now `vendor.mod` is read like a `go.mod`, and in a tree with neither the
imports vote for the path of the root: the longest tail of an import that is a
directory of the tree shows the prefix before it, and the prefix with most
votes, at least three and at least half, wins. All sixteen have a score now.
The first run gave 44 to 15 in A and 39 of 39 unmoved in C; its files are kept
beside the last. The second gave 51 to 17.

A review of the reader, by reading and by small trees built to break it, then
found three mistakes. A variable of an interface type counted as an abstract
export. A file with no package clause could stand for its package. A nested
module used the root path inferred for a tree without modules. After the fixes
two pull requests of A changed their number, by 1 and by 48 points.

Acyclicity rose in 8 of A, in a language without cycles. One was read:
LumeWeb/portal 614, "fix import cycle". The branch before it held a real cycle
between two packages and did not build. The other seven were not read.

The edges were compared with `go list` in eight repositories, from gin with 58
files to cockroach with 5,870 and 459,762 edges of the reference. The reader
has every edge of the reference in all eight. One mistake was found on the
way: in golang/tools, a directory with one real file and one `package main`
file behind `//go:build ignore` gave its package to `main`, and 19 edges of
17,796 were lost. On a tie the name of the directory now wins. The edges that
ascore has and the reference lacks, from 5 in cobra to 14,115 in cockroach,
come from the design: `go list` reads one platform and ascore reads every
file. A sample of 30 in each repository was sorted by a script, not read by
hand, and every one has a file behind a build constraint at one end. A fourth
run of the pull requests after that fix moved two of them by one point. To
give the edges to the comparison, `ascore --edges` was added.

A review of the pull request found six more mistakes, each shown on a built
binary. `ascore findings` saw one file of an imported package where the score
counted all. Two `go.mod` files of one module path led an import to the wrong
directory. Generator files of `package main` took the imports of a real
package they outnumbered. A file beside an entry point counted as unreachable,
because a package does not import itself. With `--include-tests` a test file
became the target of an import. Names starting with `_` were scanned, which
the Go tool skips. After the fixes the comparison with `go list` still finds
every edge in all eight, and a fifth run of the pull requests moved two by one
point: the score rises in 51 of A, not 52.

The same review showed what the rule "an edge to every file" costs. One import
of a package of twenty files makes the importing file a god file, over the
budget of fifteen, and no change to that file can mend it. This is open.

One rule carried over from
the Rust script left out 17 pull requests of A that change many test files; it
was not changed after the numbers were seen.

`score_version` is 9, because a tree with Go files beside other languages gets
another number.

## 18 December 2026. The Go package becomes the node

The entry above left one thing open: an import of a package of twenty files
gave the importer twenty edges. The cause was the node. Go builds a program
from packages. Names, visibility, compilation and the ban on cycles work by
package, and a file decides only its imports and its build constraints. So
the node of the graph is now the package. The files of a directory that
declare its package name become one node after parsing, shown as `dir/*.go`.
An import is one edge between two packages. The two methods the interface
had for Go alone, for the other files of a package and for their shared use,
are gone. `score_version` stays 9: no release has had Go.

The pull requests were measured a sixth time, the same 86 and 42.

| Condition | Needed | File as node (fifth run) | Package as node (sixth run) |
|---|---|---|---|
| Documentation: the score stays | 9 of 10 | 42 of 42 | 42 of 42 |
| Dependency removed: rises against falls | 2 to 1 | 51 to 17 | 42 to 25 |
| Dependency removed: the score moves | half | 68 of 86 | 67 of 84 |
| Dependency removed: fan-out or coupling better | half | 65 of 86 | 57 of 86 |

The second condition is not met: 1.68 to 1. The protocol says that the falls
are then read one by one, and they were. 18 of the 25 are moves of 25 points
or less, the margin `compare` treats as no change. Four break a dependency by
adding a package and three by moving code between packages; in a graph of 13
to 38 packages one new node costs 34 to 62 points. No fall came from a wrong
graph. Among moves of more than 25 points 17 are rises and 7 are falls. With
a file as the node, one removed import of a large package took away as many
edges as the package had files, so the earlier ratio owed part of its size to
the rule that is now gone.

Two more things showed. The rule "at least 20 Go files" of the measuring
script read the count of the report, which is now packages, and dropped 11
pull requests; the script now counts files on disk, and the run was repeated.
And in a tree of several languages a Go package weighs as one TypeScript
file: hashicorp/nomad, 640 JavaScript files and 171 Go packages, has fewer
than half of its nodes in any import and gets no score, where it had one.

The edges were compared with `go list` again, now between packages
(`notes/calibration/go/edges/results.md`). Six repositories of eight are at
99.9 to 100 %, etcd at 99.55 % and kubernetes at 92.47 %. All 1,629 missing
edges have an import that stands only in generated files (`*.pb.go`,
`zz_generated*.go`), which ascore leaves out. With files as nodes such files
were on neither side of the comparison. The extra edges, 343 in all, come
from files behind build constraints in every sampled case.

## 21 December 2026. Vue, Svelte and Astro components (issue 2)

A component is not a new language. Its scripts are JavaScript or TypeScript,
so the work was to cut the scripts out of the file and hand them to the
reader that exists. A scanner of about 150 lines finds the `<script>` tags
and Astro's frontmatter; the template is not parsed. A ready parser was
considered first: the partial loader of `oxc_linter` does the same cut, but
it lives in the linter crate, and the Vue, Svelte and Astro compilers are
each a dependency larger than ascore.

Two things the issue did not foresee showed in the first runs.

The reader of TypeScript takes an import for a type when no name of it is
used as a value in the file. In a component the template uses the names, and
only the script is read, so `import Button from './Button.vue'` looked
unused and its edge became a type edge. In a component that inference is now
off; `import type` still counts.

The second was SvelteKit. The reader was run on four repositories against
release 0.9.2, each at the head of its default branch on 20 December 2026.

| Repository | Component files | Edges before | Edges after | Unresolved local imports before | After |
|---|---|---|---|---|---|
| element-plus/element-plus | 1,023 | 2,402 | 3,700 | 235 | 8 |
| huntabyte/shadcn-svelte | 2,191 | 231 | 7,231 | 732 | 35 |
| withastro/starlight | 94 | 222 | 329 | 56 | 55 |
| vuejs/vitepress | 76 | 161 | 386 | 89 | 75 |

The first run of shadcn-svelte gave 2,535 edges, not 7,231, and 8,450
external imports where 0.9.2 had 1,372. The repository writes 4,779 imports
of `$lib`, the alias SvelteKit gives to `src/lib`. The tsconfig that defines
it is generated into `.svelte-kit` and is not in the repository, so every
such import was taken for a library. Now `$lib` leads to `src/lib` of the
nearest directory with a `svelte.config.js`, when no tsconfig of the
repository resolves it. On a machine where the project was built the
generated tsconfig would have resolved the alias, and in a fresh clone it
would not: the rule also closes that difference.

The largest cycle finding of shadcn-svelte was read by hand: nine components
of the block viewer, where `block-viewer-code.svelte` imports a context from
the module script of `block-viewer.svelte`, which imports it back. The lines
the finding names are the lines of the file.

What was not done. No pull requests were measured: the rules for imports are
those of TypeScript, checked on 81. No speed budget was added: the cut is one
pass over the text, and the two large repositories scan in 0.05 seconds.
Components used in a template without an import are not edges, and in a Nuxt
application that is most of them.

`score_version` goes from 9 to 10, because a tree with components counts
them now. A tree without them keeps its number, and the four pinned scores
did not move.

## 21 December 2026. Timed beside fifteen similar tools (issue 61)

ascore says it is fast, and until today nothing stood beside that claim.
`docs/tooling.md` said dependency-cruiser and madge "take many seconds on a
large repository" and gave no number.

What was done. Fifteen tools of `notes/similar-tools.md` were installed at
pinned versions and timed with hyperfine on the four repositories of the
speed budget, on one laptop, an Apple M3 with 8 cores and 16 GB. The rules
were written before the first run: default settings, a limit of 600 seconds,
the number of runs set by one trial run (20, 10 or 5), and a tool that fails
stays in the table. The scripts are in `tools/speed/compare/`, the results in
`tools/speed/compare/results/`.

The numbers, as medians. On microsoft/vscode ascore took 347 ms, and 568 ms
with the test files. The nearest was fallow: 4.2 s for its architecture
check alone and 5.1 s for its full run with a warm cache. codeint took 6.0 s,
knip 7.5 s, deslop-please 11.6 s, sentrux 12.8 s, smackdebt 15.1 s, architect
48.7 s, madge 52.3 s, trellis 67.2 s, skott 99.0 s and dependency-cruiser
110 s. On django/django ascore took 55 ms and codeint, the nearest, 463 ms.
On rust-analyzer it was 132 ms against 524 ms, and on kubernetes 551 ms
against 8.1 s.

Peak memory differs more than time. ascore used 172 MB on vscode. fallow and
codeint used over 5 GB, architect 8.3 GB and trellis 9.8 GB.

What went against ascore, or nearly did.

- ascore skips test files by default and most of the others read them. On
  django that is 791 files against some 3,000. So ascore was timed a second
  time with `--include-tests`, and the ratios in the table are to that run.
  On kubernetes the tests make ascore three times slower: 1.65 s.
- The others do more in their time. fallow and codeint look for dead code
  and duplication too. The table says what each run did, and it has the
  graph-only run where a tool offers one.
- The laptop is faster than a GitHub runner, up to three times for ascore.
  The issue asked for a run on a runner too. The owner decided that the
  laptop is enough: whoever doubts the numbers can run the two commands.

What went wrong on the way.

- The first counts of files were wrong for madge: 554 instead of 16,690. The
  script read the trial run through a pipe, and Node dropped most of 11 MB of
  JSON when the process exited. The output goes to a file now.
- `madge --circular` exits 1 when it finds cycles, and the script took that
  for a failure. Both rows were measured again.
- hyperfine was told to ignore exit codes, because half the tools exit 1 on
  findings. That could hide a crash, so the script now compares the exit
  code of every timed run with the codes the tool is allowed.
- The release binary of sentrux wants OpenSSL from Homebrew. The first try
  borrowed the libraries from another application on the machine. That
  cannot be repeated, so `openssl@3` was installed and is named as a
  requirement.
- unknot runs out of memory on vscode with Node's default heap. It stays in
  the table so, with a second row for a heap of 24 GB.
- The npm package named `trellis` is another project. The tool is built
  from source, and so is architect, whose npm package is two major versions
  behind its release.

Not timed: desloppify, which needs a language model, and archkeel, which
checks a contract that must be written by hand.

Conclusion. The sentence about dependency-cruiser and madge now carries
numbers: 110 and 52 seconds. On these four repositories ascore is 4 to 15
times faster than the nearest tool by its default run, and 4 to 7 times with
the test files read.

## 22 December 2026. Beside similar tools on pull requests with a known effect (issue 60)

Yesterday the tools were timed. Speed does not say who is right. The owner
asked for reference cases to check the tools against, or at least to see
whether they show the same trends.

ascore already had such cases: pull requests whose authors say that they
removed an import cycle, pull requests on documentation, and ten large
clean-ups. The other tools had not been run on them. ascore's rules were also fitted
to them, so a new set was collected, 201 pull requests from repositories that
the calibration had not used.

What was run. Thirteen tools, ascore among them, each on the languages it
reads, on the tree before and the tree after, with a limit of 600 seconds for
a run. The lists hold 477 pull requests and cases: 10 reference cases, 201 new
and 266 old. 476 were measured. The repository of one old one,
dariodaddamio/concordia, is gone from GitHub. The rules were written before
the measurement, in `calibration/similar-tools/protocol.md`. A number has
moved when it changed by more than a quarter of one percent of its scale. A
count of cycles has moved when it changed at all.

What came out on the new set. Twelve pull requests have fewer than 20 source
files and were left out, so 189 remain.

- Documentation, 61 pull requests: every tool held its number on every one
  that it read.
- Removed cycles, TypeScript, 43: ascore got better on 27, madge on 25,
  sentrux on 24.
- Removed cycles, Python, 41: ascore got better on 18, codeint on 11,
  deslop-please and smackdebt on 10.
- Removed cycles, Rust, 44: ascore got better on 23, deslop-please on 22,
  smackdebt on 18.

On the reference cases ascore got better on 7 of the nine that should get
better, and stayed the same on two. fallow, madge, dependency-cruiser and
codeint got better on 6. No tool got better on the two where ascore stayed.

Do the tools show the same trend? Partly. On the new pull requests that remove
cycles ascore and another tool seldom moved in opposite ways: at most 4 times
with any tool but archy, where it was 7 of 34. But often one moved and the
other stayed. ascore went the same way as madge on 32 of 41, as codeint on 27
of 37 in Python, and as deslop-please on 27 of 40 in Rust. The choice of tool
is not only a choice of speed.

Where another tool did better than ascore.

- ascore gives no score when fewer than half of the scanned files import
  another scanned file or are imported by one. That cost it 12 of the 189 new
  pull requests, 7 of the 265 old ones and one reference case. Among them are
  python/cpython, saleor/saleor, rust-lang/rust-analyzer and spack/spack.
  sentrux, codeint and smackdebt gave a number on every one of those trees.
- The reference case it lost is microsoft/TypeScript, the one that should get
  worse. Six tools showed the fall and ascore could not.
- In Python ascore's own count of cycles fell on 6 of the 41 new pull
  requests. For codeint it fell on 11, and for archy, deslop-please and
  smackdebt on 10, and for sentrux on 7. On 13 of the 18 where the score got better the count did
  not change, so something else moved the score.
- ascore got worse on 2 new pull requests in Python that say they remove a
  cycle: tenstorrent/tt-metal 5061 and idergunoff/geovel_1.0 316.
  deslop-please got worse on none.
- In Rust the lead over deslop-please is one pull request. Among those that
  were read it is 23 of 43 against 22 of 41, which is no lead. On 12 of the 44
  ascore's count of cycles fell and the score stayed within the margin.
- On the old Rust set, which ascore's rules were fitted to, smackdebt got
  better on 63 of 91, codeint on 55 and ascore on 51. On the old TypeScript
  set, of 35, unknot and madge got better on 20, dependency-cruiser and
  codeint on 19, and ascore on 18.

What this does not show. The sets are about import cycles. A tool that weighs
complexity or duplication may be right and still not move. The titles were
believed and the changes were not read, so some pull requests may remove no
cycle that a reader of imports can see. The tools ran with no dependencies
installed.

What was not done. The causes were not looked for: neither why ascore missed
what others saw, nor why some tools failed on some trees. The failures are
counted at the end of the protocol. No rule of ascore was changed.

Conclusion. On pull requests it had not seen, ascore got better more often
than any other tool in TypeScript and Python, and about as often as deslop-please
in Rust. It gave no score where three others gave a number, and in Python its
count of cycles fell less often than that of five others. The tables are in
`similar-tools.md`, under "On pull requests with a known effect".

## 22 December 2026. Why the score and the count of cycles parted (issue 95)

The comparison of issue 60 left three things without a cause. ascore was run
again on both trees of the 27 pull requests, and this time every metric and
count was kept, not the score and one count. Six of the pull requests were
read.

**Python: the score rose on 13 pull requests where the count of cycles stood
still.** On 10 of them a cycle was removed, and ascore saw it. It was a cycle
through an import inside a function. ascore reports such a cycle apart, as a
potential cycle, and it costs half. The comparison recorded `counts.cycles`,
which holds only the cycles of imports at the top of a file. On all 10 the
count of files in potential cycles fell, on 6 of them to nothing. So the line
"its count of cycles fell on only 6 of 41" measured the field that was
recorded and not what ascore knows. The fault was in `measure.py`.

The other three did not remove a cycle that ascore can see. In
ns-ylmz/personal-ats-agent 30 and jacobcy/vibe-coding-control-center 2261 the
score rose through coupling: files came to depend on fewer other files. In
fworks-tech/arxiv-manager 11 one module was split into five, modularity rose,
and the files in potential cycles went from 15 to 17. Of the seven other tools
that read this last one, five did not move and two got worse.

**Rust: the count fell on 12 pull requests where the score stayed within the
margin.** These trees hold from 44 to 7,055 cycles, and the pull requests
removed from 1 to 40 of them. Acyclicity is made from the share of files that
are in a cycle, not from the number of cycles. On 6 of the 12 that count of
files did not change at all: a cycle was cut inside a tangle and the tangle
held together. On 4 it fell by 2 to 5 files, and on 2 it rose. The score moved
by less than 25 points on every one. This is the formula doing what it says.
It also means that ascore does not reward the first cuts into a large tangle
in Rust, where deslop-please, which counts cycles, got better on 4 of these
12.

**Python: the score fell on two pull requests of the set of removed cycles.**
Both add a cycle as ascore counts them.

- tenstorrent/tt-metal 5061, "fixed circular dependencies in ttnn". Before,
  the files of `ttnn/operations` began with `import ttnn.core as ttnn`. After,
  they begin with `import ttnn`, and `ttnn/__init__.py` imports each of them.
  That is a cycle of 12 files at the top of the files. Python runs it, because
  the package is half made when the import comes back. ascore's count of
  cycles went from 1 to 12. pyscn got worse too, and the other six tools did
  not move.
- idergunoff/geovel_1.0 316, "lazy import to avoid circular dependency". It
  adds four lines and removes none. The new import is inside a function, and
  it closes a potential cycle of 4 files where there was none. sentrux,
  codeint and smackdebt got worse as well. The title is honest: it claims no
  removal, and the import is lazy so that no cycle forms when the files load.
  The pull request does not belong in a set of removed cycles. ascore charges
  half for such a cycle, and here it did.

The titles were believed when the list was made. The first says the opposite
of the change, and the second was taken for a removal that it never claimed.

What was not done. The other 5 of the 18 Python pull requests, where the score
and the count both moved, were not looked at. Nor were the 3 of the 7 Rust
pull requests where deslop-please got better and ascore's score stayed while
its count of cycles did not fall: the count stood still on
IliasAlmerekov/aegis-shellguard 717 and rose on rustls/rustls 2869 and
plethu/recite 356.

Conclusion. None of the three is a fault in ascore's reading. One is a fault
in the comparison, corrected in `similar-tools.md`. One is the price of
counting files and not cycles, and it is worth a thought for Rust. One is two
pull requests that add a cycle and were listed as removing one. No rule was changed.

## 22 December 2026. The trees that got no score (issue 96)

In the comparison of issue 60 ascore gave no score on 20 repositories, where
sentrux, codeint and smackdebt gave a number. The rule is that a tree with
fewer than half of its files connected by imports is not measured. Each of the
20 was cloned at the commit of the comparison, and the files without imports
were counted by folder. Where a folder looked like the cause, ascore was run
again without it.

The rule was right every time: in none of the 20 did it hide a score that
would have rested on a well-read tree. But the causes are of three kinds.

**Ten trees have nothing to read.** They are collections of scripts that do
not import each other, examples that are projects of their own, or code that
is joined without imports. microsoft/TypeScript before its move to modules is
the case the rule was made for: 20 connected files of 658.
adafruit/Raspberry-Pi-Installer-Scripts is 22 scripts with no import between
them. The others are Curbob/LobsterBoard, dpmaturana/AWS-email-agent,
0xsline/awesome-deepseek-harness, autozimu/LanguageClient-neovim,
makekosmos/dictation, msa-studio/logicodex,
prazdevs/pinia-plugin-persistedstate and oven-sh/bun at a commit of 2024.
The last was read only by its folders: benchmarks, examples and built-in
modules.

**Eight trees are drowned by files that are not the program.**

| Repository | The folder | Connected with it | Without it |
| --- | --- | --- | --- |
| saleor/saleor | `migrations`, in every application | 1,066 of 2,165 | 957 of 968 |
| readthedocs/readthedocs.org | `migrations` | 336 of 711 | 319 of 355 |
| coralnet/coralnet | `migrations` | 144 of 356 | 141 of 211 |
| unicef/giga-maps-backend | `migrations` | 206 of 419 | 173 of 206 |
| rust-lang/rust-analyzer, 2020 | `crates/ra_syntax/test_data` | 326 of 695 | 326 of 329 |
| strf0x1/construct | `bench` | 385 of 955 | 329 of 334 |
| TrenTorch/TrenTorch | `data` | 164 of 1,304 | 158 of 208 |
| spack/spack | `var`, known since the Python calibration | 341 of 779 | 314 of 325 |

All eight get a score once the folder is left out. Four of the eight are
Django projects. A migration is a file that the framework finds by its name,
and it names the one before it in a string, not in an import.

**Two trees ascore does not read well.**

- three-types/three-ts-types: 0 connected of 964, and 2,667 relative imports
  not found. The files are `.d.ts`, and they import each other as `./X.js`.
  ascore looks for `X.ts`, `X.tsx`, `X.js` and `X.jsx`, and not for `X.d.ts`.
- python/cpython: 269 connected of 906. The modules of `Lib` import each other
  by their bare names, as in `import os`, and ascore does not take `Lib` for a
  folder that imports start from. Run on `Lib` alone it finds 670 connected of
  687.

What was decided. The rule stays. The owner chose one change of the four that
were put to him: when a tree is not measured, ascore now names up to three
folders that hold most of the files without imports, and says that
`--exclude` leaves a folder out. A folder is named when four in five of its
files are without imports and no folder above it is so. Folders of one name
are joined as `**/name/` when four in five of the files in all folders of
that name are without imports. Any other folder is written from the root, as
`/bench/tasks/`, because a bare `tasks/` given to `--exclude` would also
match a folder of that name deeper in the tree. Nothing is named when the
folders hold fewer than half of the files without imports, so
python/cpython and the 22 scripts of adafruit get no hint. On the eight trees above it names the folder of the
table first, or one inside it, and for the four Django projects it says
`**/migrations/`. With the first folder it names left out, each of the eight
gets a score. No
score of any tree changes.

What was not done. The `.d.ts` case is not fixed, `migrations` is not left
out by default, and nothing is done about `Lib`. Each would change scores and
needs the calibration sets run again. `compare` still shows no score when
one side is not measured. The names of the folders are not in the JSON.

What the review of the change found, and what was done. The first version
printed `data/`, which `--exclude` matches at any depth; it joined folders by
name when a connected folder shared the name; and it said "mostly in" of a
folder with one file. All three were reproduced and fixed, as said above.

What is still weak. Where the scripts of a tree lie in a few folders, the
hint names those folders, and `--exclude` then leaves out the program
itself. It named a folder on 7 of the 10 trees that have nothing to read, and
with that folder left out five of the seven got a score for what was left. The hint says "if a
folder holds no source" and leaves the judgment to the reader.

## 22 December 2026. A first look at repositories before and after coding agents

This was measured on 17 December with ascore 0.7.0 and is written down now,
because an article leans on it. The plan, the data and the script are in
[`calibration/agents-pilot`](calibration/agents-pilot/README.md).

What was asked. Did the score of popular repositories fall in the year when
coding agents became common? The plan was written before any score was
computed, and it expected a fall.

What was found. Of the 200 most starred TypeScript and Python repositories,
140 had a score and at least 50 connected files in all four Decembers from
2023 to 2026. The median change of the score in a year was 0, then 0, then
15.5 points up. In the 81 repositories that hold a file of instructions for
an agent in December 2026 it was 6 down, 7 down and 89 up. In the 59 without
one it was 0, 1 up and 0. The expectation failed.

What it does not show. It does not show that agents improve the import
graph. The repositories with an agent file grew faster in the last year, by
27 % of connected files at the median against 4 %, so the groups differ in
more than the file. With the growth of each repository in the regression,
the third year stands 79 points above the first, with an interval from −47
to +199, so it cannot be told from the first. Stars counted today favour
survivors. A file of
instructions says little about who writes the commits. And the formula has
changed since 0.7.0.

Measured again with 0.10.0 on 22 December, the picture is the same: 0, 0 and
13 points up for the 139 repositories that could still be downloaded, 78 up
in the last year for the 80 with an agent file and 0 for the 59 without. With
growth in the regression the third year stands 85 points above the first,
from −24 to +191.

What is next. A proper study needs repositories where the share of agent commits is known, every
commit measured, and the rules written first.

## 22 December 2026. The number is called a score of the import graph

No metric changed. The words did.

The README, the package description and the charts called the number an
architecture score. It is not one yet. It reads imports, so it scores the
import graph: cycles, modularity, coupling, fan-out. It does not see how data
is laid out, what happens at run time, or whether a boundary is in the right
place. And of its seven sub-metrics only acyclicity has been checked beside
other tools.

So the texts now say three things. What it is today: a score of the import
graph. Why that is worth having: it is exact, it needs no model and no
network, and it can be checked against clean-ups that maintainers announced.
Where it is going: a score of architecture, with each new measure checked the
same way before it gets a weight.

The name ascore stays, and so does the name of the pull-request check,
`architecture`, because branch protection refers to it.

## 30 December 2026. A count of outside libraries sees a module split

No metric changed. A measure was tried outside ascore.

The reason was one commit. In gitlab-org/api/client-go a contributor gave the
`config` package and the GraphQL tests a `go.mod` of their own, and the root
module's list of direct requirements went from 15 lines to 7. No import in any
source file changed, so the score stayed the same. All 75 commits of that
author in two GitLab projects moved the score by one point together. Most of
them clean tests and comments, which ascore does not read, and that is as it
should be. The split is another matter. It is a decision about structure, and
ascore did not see it.

The measure is called the footprint: the mean, over the Go files of a tree,
of the number of outside libraries that the file's module imports. The
protocol and the thresholds were written first, in
`calibration/outside-libraries/protocol.md`.

What it showed. In 48 pull requests whose title says that code moves to a
module of its own, the footprint fell in 42 and rose in 1. In 35 that say a
third-party library is removed, it fell in 25 and rose in none. In 40 about
documentation it never moved. In the 75 commits of the one author it fell in
the split, from 12.00 to 6.02, and stayed in the other 74. All four
conditions of the protocol are met.

What it does not show. In 12 of the 42 falls no module that existed before
lost a library. The mean fell because some files now live in a new module
with fewer libraries, and in one case the tree gained two libraries and the
footprint still fell. So one number for the tree can improve when nobody
carries less. The count of libraries of each module does not have that
fault. The measure also leaves out the libraries that reach a module through
another module of the same tree, and it does not see a split that moves test
files only.

How many trees it can speak of. Of the 40 documentation repositories, which
were not chosen for their modules and have at least 1000 stars, 24 have more
than one `go.mod`.

What is next. Nothing is decided. The measure has no weight and is not in
ascore. Go only.

## 30 December 2026. Five numbers for outside libraries, and all five fell

No metric changed. The footprint of the entry above could not be a part of
the score: it is a count and not a number between 0 and 1, and it improved
when files moved to a small new module. So five measures between 0 and 1 were
tried, one after another. Each had its protocol written first, and each was
checked by a separate agent that was told to look for where it fails, on pull
requests the earlier ones had not seen. The folders are in
`calibration/outside-libraries/`.

1. **Excess** (`excess/`): what a package's module carries and the package
   does not need. It rose when a package began to need more, because the gap
   closes from both sides. And its premise was wrong. A package was imported
   from an empty module with `go get`: the measure charged 122 libraries, and
   the user's `go.mod` got one.
2. **Exposure** (`exposure/`): what a package needs, plus a fraction for what
   its module only carries. With the fraction it was the count of libraries
   again (rank correlation −0.85). Without it, it did not see a split. And a
   split turned out to change no build: packages left behind in five real
   splits were built from the same modules before and after. Only the graph
   from which versions are chosen shrank.
3. **Isolation** (`isolation/`): the share of the lines of code that need no
   outside library, followed along the imports of the tree. It did not see a
   wrapper, since the packages behind it still need the library. Lines were
   noise as large as the signal.
4. **Direct imports** (`direct/`): a mean over packages of
   `1 / (1 + libraries the package imports itself)`. The nearest of the four.
   It stood still on documentation (47 of 48), rose when a library was
   removed (35 rises to 5 falls of 58), did not repeat `coupling` (−0.14) or
   `fan_out` (0.04) and spread well (quartiles 0.44, 0.60, 0.76). It failed
   on the pull requests that say they isolate a library: 30 rises and 15
   falls of 64, where half and two to one were asked, and in 13 of the 30
   rises no package had fewer libraries. One package that re-exports every
   library would lift argo-workflows from 0.405 to 0.994.

5. **Exposure that fades with distance** (`decay/`): a library counts 1 for a
   package that imports it, `α` through one package of the tree, `α²` through
   two. It was derived from the third and the fourth, which are its two ends.
   It stood still on documentation (49 of 49) and saw a wrapper made on real
   graphs by script (54 of 54). On the pull requests that say they isolate a
   library the best candidate rose in 31 and fell in 27 of 68, and no value of
   `α` out of 21 met the condition. An empty package that only forwards
   imports raised the number in 51 of 57 trees.

   The protocol also claimed a proof that a number cannot be free of size,
   never reward additions and still count every part. The checker found the
   proof holds only for a tree that contains the same part twice, and gave a
   counterexample. The conditions it was meant to excuse can be dropped on a
   plainer ground: a new package moves a mean by its distance from the mean
   over the number of packages.

What was learned about the world, apart from the measures. A split of a Go
module changes what a user's version graph holds and not what he builds.
People who isolate a library remove direct imports of it. Titles that speak
of isolation name a service as often as a library. And in a third or more
of the pull requests that claim an isolation the direct imports of outside
libraries, read package by package, do not go down.

What is next. Nothing is added to the score. The commit that began this, the
split in client-go, changes no build, so there was nothing in the import
graph for the score to see.

## 31 December 2026. What good architecture means: the reading (issue 103)

No metric changed. This was reading.

The question was what people mean by a good architecture and what of it a
tool can measure. The answer is in `notes/good-architecture.md`. The sources
use the word in at least seven ways, and source alone reaches three of them.

The sources were found twice by keyword and once by walking the citation
graph around 46 of them, and each was graded on two axes taken from a book
project of the same author: the design of the study, and how strong a claim
may rest on it. Of 81 rows in the register three are at the top level, and
none of the three is about a measure of the whole graph.

What it says of ascore. Acyclicity has the most weight, the most checks and
the best evidence outside: in 17 Java applications a class in a cycle had
58.3% more defects with size controlled (Sosa, Mihm, Browning 2013).
Coupling and modularity hold 34% of the weight and were never checked alone,
and modularity has no support in the literature either. The main sequence
has the weakest evidence outside and the worst record in our data. Dead code
holds 11% and belongs to none of the seven meanings.

The nearest study to our calibration is by Paixão and others: in seven Java
systems, 40% of changes meant as refactoring made package cohesion or
coupling worse. We found none that takes clean-ups not chosen by the
measure, in several languages, and tests several measures of the graph.

What is next. The note lists six things to check, in order of how well each
can be checked. The first is to test each part of the score alone on the
sets already on disk.

The sources were then read in full where they could be had: of 111 papers 64
were read in full and 47 were not reached. The register now has 144 rows,
eight of them at the top level, and still none of the eight is about a
measure of the whole graph. Four corrections matter most here. One small
experiment on two Java systems removed class cycles and saw run time and
memory fall, so the claim that no study shows a gain now covers only defects
and effort. In 12 Java systems the classes inside cycles changed
significantly more in only 2. History predicted defects better than code
metrics in 700 projects, but the lead vanished when the effort to inspect the
code was counted. And folders are often not the components: in four systems
whose engineers confirmed the architecture, 33% to 92% of components did not
match a package or directory, which bears on modularity, scored over the
folder tree. A fourth pass tried the 48 papers still unread, read 16 in full
and did not reach 32; three more were read after the owner opened them by
hand, and 29 are left. Two of its corrections matter most for modularity: a
pilot on nine systems, with no control for size, found correlations of both
signs between the Modularization Quality of packages and bug counts, and in 100
Java libraries the package structure was mostly far from optimal cohesion and
coupling.

## 31 December 2026. Each part of the score beside plain counts (issues 108 and 113)

Step 1 of issue 113: a yardstick, with no change to the formula. The protocol
was written before the measurement and lies with the scripts and the tables
in `notes/calibration/yardstick/`.

What was done. The 419 pull requests already in the register were measured
again with one build, ascore 0.10.0 and score version 10; the older runs had
used four versions. 417 were measured and two Rust repositories are gone.
For each part, the change over a pull request was compared between clean-ups
and controls, and the same was done for the count of files and the count of
edges, each count taking the direction that suited it. The gate: the part
separates clean-ups from controls better than the better count, with the
95 % interval of the difference above zero.

What came out.

| Part | Weight | Beats the counts on | Clean-ups that moved it and raised it |
| --- | --- | --- | --- |
| `acyclicity` | 22 % | TypeScript A, Python, Rust; not Go, not TypeScript B | 84 % to 100 % |
| `coupling` | 17 % | none; on the four A sets the gain is between 0.000 and +0.059 and every interval holds zero, and on TypeScript B it is −0.333 | 61 % to 91 % |
| `modularity` | 17 % | none | 33 % to 65 % |
| `fan_out` | 13 % | none, with any budget from 5 to 30 | 46 % to 81 % |
| `main_sequence` | 9 % | none | 44 % to 59 % |
| `boundaries`, `dead_code` | 11 % each | not measured: the trees have no rules and no entry points | |

The whole score beats the counts on TypeScript A and on Python. On Rust the
interval touches zero, and on Go the score separates worse than the count of
files, 0.601 against 0.674.

`modularity` fell more often than it rose on the clean-ups of TypeScript A
(7 up, 14 down), Rust (36 and 50) and Go (32 and 36). Its level follows the
size of the tree: the rank correlation with the count of files is +0.53.
The level of `fan_out` falls with size, −0.53 with files and −0.61 with
edges, so two parts with 30 % of the weight between them follow size in
opposite directions. No budget of `fan_out` gave a gain above zero on any
set; 15 is as good as the others and as unsupported. The changes of
`coupling` follow those of `acyclicity` with a rank correlation of +0.42,
which fits the suspicion that it counts cycles a second time and does not
prove it.

Against the expectation. Right about `modularity` and `main_sequence`. Wrong
about `acyclicity` in Go: 72 of the 86 Go clean-ups had no cycle before, and
the part moved in 10. Wrong about `coupling`: it moves the right way and
still does not beat the counts. Wrong that `fan_out` barely moves: it moved
in 81 of 90 Rust clean-ups, 37 up and 44 down.

The check. A second agent, GPT through the Codex CLI, was told to disagree.
It recomputed the directions and the separations for four measures on Rust
and on Go from the reports, and they matched. It struck two readings. That
Go's rule against package cycles explains the Go result is not shown by
these data; they show only that few Go clean-ups had a cycle to remove. And
the gate is not blind to everything but cycles: the whole score passes it on
two sets, so a part that fails has failed a test it could have passed. It
also asked that three things be kept apart: moving the right way, separating
from controls, and beating the counts. `coupling` does the first two and not
the third.

Limits. 119 of the 123 controls have identical reports before and after, so
a control is "nothing moved" and the baseline to beat is "clean-ups add
files". The sets were chosen by titles, most of them about cycles, and they
chose rules of ascore before. A part that fails here has shown no gain on
this material; it has not been shown useless. No weight changes. By property
1 of issue 113 the parts other than `acyclicity` have no claim to their
weight yet, and steps 2 to 5 must give each a set on which it can be tested.
The edges of all 834 trees are kept outside git, so the parts of step 2 can
be tried on them without fetching again.

## 2 January 2027. The score derived from the cost of a change, and proved in Lean (issues 116 and 117)

The owner said the work on measures had been too informal and asked whether a
formal language could carry it. Three surveys were run: of the repository, of
the tools, and of the theory.

What the surveys found. The properties of the score are written in
`docs/score.md` as prose; none was proved and no test checked one on generated
graphs. The literature has ready sets of axioms, for coupling and cohesion
(Briand, Morasca and Basili 1996), for clustering quality (Van Laarhoven and
Marchiori 2014) and for centrality (Boldi and Vigna 2014). We found no
property of a software metric proved in a proof assistant; that rests on a
few searches. Issue 116 records the survey and a procedure for admitting a
measure.

The base. The owner's claim was that the principles of design exist to make a
change cheap and to contain its errors. From it: a dependency is defined by
what a change does. `p(v|u)` is the probability that a change starting in `u`
forces an edit of `v`, and `π(u)` is how often a change starts in `u`. The
cost of one change is reading everything that may break, editing what was
forced, and the loss from forced edits that were missed. `Q` is the expected
cost. The owner decided two things: the unit is the file for now and the
function later, and history is for verification and calibration, not an input
of the score.

What followed. Seven statements, T1 to T7, in issue 117. Propagation cost is
a special case: with every file equally likely to change and only reading
counted, `Q = 1 + (n − 1) · PC`. Acyclicity enters the same term through
reach, so the score counts it twice. Modularity, the main sequence and dead
code, 37% of the weight, do not follow from the base as written.

The check. All 4,165 directed graphs with up to 4 nodes were enumerated, each
with a forcing matrix that keeps to the imports and one that does not, in
exact arithmetic, and no statement failed. Then the model was written in
Lean 4.37.1 with Mathlib, in `formal/`, and the statements were proved as 11
theorems with no extra hypothesis.

What the check caught. The formulas stood. Three sentences around them did
not. The caption of T7 claimed the whole unseen error cost where the formula
gives the surcharge for being hidden. The error sum includes the origin, so
the model lets a person forget the file the change began in. And `Q` as a
whole is not monotone in imports: enumeration found a graph on three nodes,
and Lean a program of two units, where one added import lowers `Q`, because a
hidden dependency became a declared one. Under the assumption that imports
bound forcing this cannot happen; that is argued by hand and not yet proved.

Limits. The proofs show that the statements follow from the definitions.
They do not show that the definitions describe how programs change. That is
five hypotheses in issue 117, the first of which may fail: in the Apache
repository 91% of files that changed together had no direct call between
them. Nothing in the formula of the score has changed.
