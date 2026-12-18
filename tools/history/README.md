# Architecture trend charts

This tool draws how the ascore number of a repository moved over its git history.

The number is not a grade. Only its change inside one repository means something. So the chart shows the change since the first measured commit and never prints an absolute score.

## Use

From a repository URL to a chart:

```
uv run tools/history/history.py https://github.com/vuejs/core --out docs/trends
```

On a laptop, 45 monthly points of a 600-file repository take 4.4 seconds once it is cloned. Tracing four steps to their commits takes 17 seconds more, because every commit inside each step is scored.

The script needs `uv`, `git` and `tar`. `uv` installs ascore and matplotlib. A URL is cloned with its full history. A local path is used as it is and is never modified.

## Options

- `--ascore PATH`: the ascore binary. Default: the one `uv` installed from PyPI. Every point is measured by this one binary.
- `--step {week,month,tag}`: which commits to measure. Default: `month`. `week` and `month` take the last commit of each calendar week or month on the default branch, by committer date in UTC. `tag` takes every tag reachable from the default branch.
- `--out DIR`: where to write `<name>.csv` and `<name>.svg`. Default: the current directory.
- `--png`: also write `<name>.png`.
- `--annotate N`: how many of the biggest steps to label. Default: 3. Only steps of at least 100 points are labelled.
- `--name TEXT`: the chart title. Default: `owner/repo` from the URL, or the directory name.
- `--since YYYY-MM-DD`, `--until YYYY-MM-DD`: measure only the commits between these dates. Default: the whole history.
- `--mark START END`: draw an orange line at a date, or a band between two dates more than 20 days apart. Use it to show where a known change happened.
- `--work DIR`: where clones go, and where an existing clone is reused. Default: a temporary directory that is removed at the end.

Commits that ascore gives no score are skipped: those with no code, and those where fewer than half of the files are joined by an import. The first commit with a score is the baseline.

## Output

The chart has two panels. The top one shows the score change in points. The bottom one shows the change of each of the six sub-metrics. The numbered steps in the top panel are explained above it: the signed change, the commit that caused at least half of it, and its subject. If more than 200 commits lie inside a step, or no single commit moved the score half as far the same way, the step is labelled with its date only.

The CSV holds one row per point: `commit`, `date` (UTC), `score`, the six sub-metrics (`acyclicity`, `modularity`, `coupling`, `fan_out`, `depth`, `main_sequence`; an empty cell means no value), and the counts `files`, `cycles`, `files_in_cycles`, `god_files`, `directories`.

The SVG is reproducible: the same data gives the same bytes.

## Cautions

- Compare a tree with its own past. Do not compare one repository with another.
- All points must come from one ascore binary. When `score_version` changes, regenerate the charts.
