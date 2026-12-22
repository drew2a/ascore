# Pilot: did the score fall as coding agents came?

A first, rough look. It makes no causal claim.

## The plan

Written on 17 December 2026, before any score was computed:

- **Trees.** The 200 most starred TypeScript and Python repositories on
  GitHub, each as it stood on 15 December of 2023, 2024, 2025 and 2026. Measured with ascore 0.7.0.
- **Kept.** Repositories with a score and at least 50 connected files in all
  four trees.
- **Years.** The first is December 2023 to December 2024, before coding
  agents were common. The third is December 2025 to December 2026.
- **Main measure.** The change of the score in a year, paired within a
  repository. The expectation was that the median change in the third year
  is lower than in the first.
- **Second measure.** Repositories whose December 2026 tree holds a file of
  instructions for an agent (`CLAUDE.md`, `AGENTS.md`, `GEMINI.md`, `.cursor`,
  `.cursorrules`, `.claude`, `copilot-instructions.md`, `.windsurfrules`,
  `.clinerules`) against those that hold none.
- **Known limits.** Stars counted today favour the repositories that
  survived. A file of instructions is a weak sign that agents write the code,
  and its absence is a weaker sign that they do not. A jump of more than 1,000
  points is often a moved folder or a rewrite and needs a look by eye.

## What was found

140 of the 200 repositories were kept. The expectation failed.

| Repositories | Count | First year | Second year | Third year |
| --- | ---: | ---: | ---: | ---: |
| All | 140 | 0 | 0 | +15.5 |
| An agent file in December 2026 | 81 | −6 | −7 | +89 |
| No agent file | 59 | 0 | +1 | 0 |

The numbers are the median change of the score in a year, in points of
10,000.

The repositories with an agent file also grew faster in the third year: the
median count of connected files rose by 27 % there and by 4 % in the others.
So the two groups differ in more than the file.

## Files

- [`trees.tsv`](trees.tsv): every measured tree, with its commit, score,
  count of connected files and whether an agent file was found.
- [`analyze.py`](analyze.py): prints the table above and draws
  [the chart](../../../docs/articles/agents-pilot.svg). Run it with
  `uv run analyze.py`.
