# Pilot: did the score fall as coding agents came?

A first, rough look. It makes no causal claim.

## The plan

This is the plan as it was written, word for word. `year-commits.tsv` is the
list of trees, kept here in [`trees.tsv`](trees.tsv). An agent file is a file
of instructions for a coding agent.

> Written 2026-12-17, before any score was computed.
>
> Data: year-commits.tsv (779 trees, Decembers 2023-2026), TypeScript and Python, most starred. ascore 0.7.0.
> Kept: repositories with all four trees and at least 50 connected files in each.
> Years: Y1 = Dec 2023-Dec 2024 (before coding agents were common), Y2 = 2024-25, Y3 = 2025-26.
>
> Main measure: yearly change of the score, paired within a repository.
> H1: the median change in Y3 is lower than in Y1. Wilcoxon signed-rank, two-sided; call it a signal at p < 0.05
> and a median difference of at least 25 points (ascore's own margin for one pull request).
> Second: repositories whose December 2026 tree holds an agent file (CLAUDE.md, AGENTS.md, .cursor, .cursorrules,
> copilot-instructions.md, GEMINI.md, .claude) against those that hold none: difference of (Y3 - Y1) between groups, Mann-Whitney.
> Control for size: regress the yearly change on log growth of files; look at what is left by year.
> Also, without a claim: share of files in cycles, propagation cost, modularity.
>
> Known limits: stars chosen today favour survivors; an agent file is a weak sign of agent use, its absence weaker;
> no causal claim can come from this; jumps over 1000 points need a look by eye (moved folders, rewrites).

The files were also looked for under two names that the plan does not list,
`.windsurfrules` and `.clinerules`. A name counted in any case and at any
depth of the tree, outside `node_modules`.

## What was found

140 of the 200 repositories were kept. The expectation failed: the score did
not fall in the third year.

The median change of the score in a year, in points of 10,000:

| Repositories | Count | First year | Second year | Third year |
| --- | ---: | ---: | ---: | ---: |
| All | 140 | 0 | 0 | +15.5 |
| An agent file in December 2026 | 81 | −6 | −7 | +89 |
| No agent file | 59 | 0 | +1 | 0 |

What the tests of the plan gave:

- **Main measure.** The change of the third year minus that of the first has
  a median of +37 points, Wilcoxon p = 0.018. By the plan's own threshold
  that is a signal, and it points up, against H1.
- **Second measure.** The same difference has a median of +103 in the
  repositories with an agent file and −4 in those without, Mann-Whitney
  p = 0.040.
- **Control for size.** The repositories with an agent file grew faster: the
  median count of connected files rose by 27 % in the third year there and
  by 4 % in the others. With the growth of each repository in the regression,
  the third year stands 79 points above the first, and the interval from
  3,000 resamples runs from −47 to +199. So with size accounted for, the
  third year cannot be told from the first. Growth itself goes with a higher
  score: 440 points for one unit of log growth, from 136 to 677.
- **Without a claim.** The median share of files in cycles was 2.7 %, 3.3 %,
  3.4 % and 2.5 % in the four Decembers (p = 0.085 for the third year against
  the first). Propagation cost went from 0.162 to 0.152 (p = 0.307).
  Modularity went from 0.365 to 0.390 (p = 0.031).

So the score rose in the last year, most in the repositories that hold an
agent file, and those are also the ones that grew. The pilot cannot part the
two.

## Measured again with ascore 0.10.0

The formula changed between 0.7.0 and 0.10.0, so on 22 December 2026 the same
trees were measured again. The score differs on 163 of the 772 trees that
have one in both measurements, by 95 points at the median. Two trees of
jitsi/jitsi-meet could no longer be downloaded, so 139 repositories are kept.

The picture is the same. The median change by year is 0, 0 and +13 for all;
−4, −9 and +78 for the 80 repositories with an agent file; 0, +1 and 0 for
the 59 without. The main measure has a median of +37, p = 0.021, and the
groups differ with p = 0.027. With growth in the regression the third year
stands 85 points above the first, from −24 to +191.

The trees are in [`trees-0.10.0.tsv`](trees-0.10.0.tsv), and
`uv run analyze.py trees-0.10.0.tsv` prints these numbers.

## What is not here

The script that chose the 200 repositories and the commit for each date was
not kept. The repositories were the most starred ones in TypeScript and
Python when the list was made, in December 2026, and each tree is dated the
15th of December of its year. `trees.tsv` has the
commit of every tree, so the measurement can be repeated without that script.

## Files

- [`trees.tsv`](trees.tsv): every measured tree, with its commit, score,
  count of connected files, three counts that the plan names, and whether an
  agent file was found.
- [`measure.py`](measure.py): downloads every tree of `trees.tsv`, runs ascore
  on it and looks for agent files.
- [`analyze.py`](analyze.py): prints the numbers above and draws
  [the chart](../../../docs/articles/agents-pilot.svg). Run it with
  `uv run analyze.py`.
