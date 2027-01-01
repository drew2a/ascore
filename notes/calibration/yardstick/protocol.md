# The yardstick: each part of the score beside plain counts

Written on 31 December 2026, before the measurement. It is step 1 of issue
113 and the whole of issue 108. No weight and no rule of ascore changes here.

## The question

Does a part of the score tell pull requests that clean a structure up from
pull requests that should change nothing, better than a count of files or a
count of edges does?

## The material

The pull requests already measured, with the commits that the older runs
recorded. No new repository is collected.

| Language | Clean-ups | Controls | Commits from |
| --- | --- | --- | --- |
| TypeScript | sets A and B | set C | `../pull-requests/results-score-version-4.csv` |
| Python | set A | set C | `../python/results.csv` |
| Rust | set A | set C | `../rust/results.csv` |
| Go | set A | set C | `../go/results.csv` |

Every tree is measured again with one build, ascore 0.10.0 and score version
10, because the older runs used four different versions. For each tree the
run keeps the full report and the list of edges.

These sets chose rules of ascore in the past. That is allowed here: the
yardstick compares parts with each other and with the counts on the same
pull requests, and it chooses nothing. A weight that is later fitted on
these sets must be checked on other repositories.

## What is measured

A measure is a part of the score (`acyclicity`, `modularity`, `coupling`,
`fan_out`, `depth`, `main_sequence`, `boundaries`, `dead_code`), the whole
score, or one of two counts: files and edges. For each pull request the
change of a measure is its value after minus its value before.

For each measure, each language and each pair of a clean-up set with its
control set:

1. **Direction.** How many pull requests of each set raise it, leave it and
   lower it.
2. **Separation.** The chance that a clean-up taken at random changes the
   measure by more than a control taken at random, a tie counting one half.
   This is the area under the curve of Mann and Whitney: 0.5 means no
   separation and 1 means every clean-up is above every control. A count has
   no good direction, so each count is given the direction that suits it
   better on that set.
3. **Gain.** The separation of the part minus the larger of the separations
   of the two counts, with a 95 % interval from 2000 bootstrap resamples of
   the pull requests of both sets.
4. **Direction among those that moved.** Of the clean-ups that moved the
   measure, the share that raised it. A control on documentation moves
   nothing, so any measure of the graph separates by moving at all. This
   share says whether it moves the right way.

Across all sets together:

5. The rank correlation of the changes of every two parts, over the pull
   requests that moved at least one of them.
6. The rank correlation of the levels of every two parts over the trees
   before the pull request, and of each part with the count of files, the
   count of edges and the edges per file.
7. For `fan_out`: the part computed from the edges with budgets of 5, 8, 10,
   15, 20 and 30 imports per file, and items 1 to 4 for each budget. The
   budget of 15 computed this way must give the number in the report, or the
   run stops.

## The verdict for a part on a set

- **Beats the counts**: the interval of the gain lies above zero.
- **Does not beat the counts**: the interval lies below zero or holds zero,
  and at least 10 clean-ups moved the part.
- **The set cannot tell**: the part was not measured on the set, or fewer
  than 10 clean-ups moved it.

`boundaries` needs rules and `dead_code` needs entry points. These
repositories were scanned without a configuration, so both are expected to
come out as "cannot tell".

## Expectation

Written before any number was seen.

- `acyclicity` beats the counts in all four languages. Most of set A was
  chosen by a title about cycles.
- `modularity` does not beat the counts anywhere. The older TypeScript run
  had it rise in 8 and fall in 13 of 35 pull requests of set A.
- `coupling` beats the counts where cycles are removed and its changes
  follow those of `acyclicity`, since both read the same reach of a file.
- `fan_out` barely moves on these sets and the budget does not matter.
- `main_sequence` does not beat the counts.

## Limits

The sets were chosen by title and half of them are about cycles, so a part
that measures something else may fail here and still be sound. A count is a
crude control for size. The check of what the result means is done by an
agent other than the one that ran it.
