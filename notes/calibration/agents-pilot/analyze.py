# /// script
# dependencies = ["matplotlib", "numpy", "scipy"]
# ///
"""Reads a table of trees and prints what the plan asked for.

Run: uv run analyze.py                    for trees.tsv, measured with ascore 0.7.0
     uv run analyze.py trees-0.10.0.tsv   for the same trees measured again
The chart is drawn from trees-0.10.0.tsv, and only then.
"""
import csv
import statistics
import sys
from collections import defaultdict
from pathlib import Path

import matplotlib
import numpy as np
from scipy import stats

matplotlib.use("Agg")
import matplotlib.pyplot as plt

matplotlib.rcParams["svg.hashsalt"] = "ascore-article"
matplotlib.rcParams["svg.fonttype"] = "none"
matplotlib.rcParams["font.family"] = "sans-serif"
matplotlib.rcParams["font.sans-serif"] = ["Helvetica", "Arial", "DejaVu Sans"]

HERE = Path(__file__).parent
CHART = HERE / "../../../docs/articles/agents-pilot.svg"
YEARS = ["2023", "2024", "2025", "2026"]
SPANS = ["Dec 2023 to Dec 2024", "Dec 2024 to Dec 2025", "Dec 2025 to Dec 2026"]

trees = defaultdict(dict)
TABLE = sys.argv[1] if len(sys.argv) > 1 else HERE / "trees.tsv"
with open(TABLE) as f:
    for row in csv.DictReader(f, delimiter="\t"):
        trees[row["repository"]][row["date"][:4]] = row

# Kept: all four trees have a score and at least 50 connected files.
kept = {
    repo: by_year for repo, by_year in trees.items()
    if all(y in by_year and by_year[y]["score"] and int(by_year[y]["connected_files"]) >= 50
           for y in YEARS)
}


def changes(repos):
    """For each of the three years, the changes of the score in these repositories."""
    return [[int(kept[r][b]["score"]) - int(kept[r][a]["score"]) for r in repos]
            for a, b in zip(YEARS, YEARS[1:])]


def quartiles(values):
    low, mid, high = statistics.quantiles(values, n=4, method="inclusive")
    return low, mid, high


with_file = [r for r in kept if kept[r]["2026"]["agent_file"] == "1"]
without = [r for r in kept if kept[r]["2026"]["agent_file"] == "0"]
groups = [
    ("all", list(kept), None),
    ("with instructions for a coding agent (CLAUDE.md, AGENTS.md, .cursor and the like)", with_file, "#0072B2"),
    ("with no such file", without, "#E69F00"),
]
print(f"repositories measured: {len(trees)}, kept: {len(kept)}")
for name, repos, _ in groups:
    medians = [statistics.median(c) for c in changes(repos)]
    print(f"{name}: {len(repos)} repositories, median change by year {medians}")


# The main measure of the plan: is the change of the third year lower than
# that of the first, paired within a repository?
first, _, third = (np.array(c) for c in changes(list(kept)))
print(f"third year minus first, median: {np.median(third - first)}, "
      f"Wilcoxon p = {stats.wilcoxon(third, first).pvalue:.3f}")

# The second measure: the same difference in the two groups.
diff = {}
for name, repos, _ in groups[1:]:
    a, _, c = (np.array(x) for x in changes(repos))
    diff[name] = c - a
    print(f"{name}: third year minus first, median {np.median(diff[name])}")
print(f"between the groups, Mann-Whitney p = {stats.mannwhitneyu(*diff.values()).pvalue:.3f}")


def growth(repos):
    """For each year, the log growth of the count of connected files."""
    return [[np.log(int(kept[r][b]["connected_files"]) / int(kept[r][a]["connected_files"]))
             for r in repos] for a, b in zip(YEARS, YEARS[1:])]


for name, repos, _ in groups:
    medians = [f"{np.expm1(np.median(g)):+.1%}" for g in growth(repos)]
    print(f"{name}: median growth of connected files by year {medians}")

# The control for size: the yearly change against the year and the growth,
# with a 95 % interval from 3,000 resamples of the repositories.
change = np.array(changes(list(kept))).T
grown = np.array(growth(list(kept))).T


def fit(rows):
    n = len(rows)
    x = np.column_stack([np.ones(3 * n), np.tile([0, 1, 0], n), np.tile([0, 0, 1], n),
                         grown[rows].ravel()])
    return np.linalg.lstsq(x, change[rows].ravel(), rcond=None)[0]


rng = np.random.default_rng(1)
n = len(kept)
resampled = np.array([fit(rng.integers(0, n, n)) for _ in range(3000)])
for name, value, (low, high) in zip(
        ["first year", "second year, beside the first", "third year, beside the first", "log growth"],
        fit(np.arange(n)), np.percentile(resampled, [2.5, 97.5], axis=0).T):
    print(f"regression, {name}: {value:.0f} points, from {low:.0f} to {high:.0f}")

# The measures without a claim.
for name, value in [
    ("share of files in cycles", lambda t: int(t["files_in_cycles"]) / int(t["connected_files"])),
    ("propagation cost", lambda t: float(t["propagation_cost"])),
    ("modularity", lambda t: float(t["modularity_q"])),
]:
    m = np.array([[value(kept[r][y]) for y in YEARS] for r in kept])
    d = np.diff(m, axis=1)
    print(f"{name}: medians by December {np.median(m, axis=0).round(4)}, third year against "
          f"first, Wilcoxon p = {stats.wilcoxon(d[:, 2], d[:, 0]).pvalue:.3f}")

if Path(TABLE).name != "trees-0.10.0.tsv":
    sys.exit()

fig, ax = plt.subplots(figsize=(9, 4.4), facecolor="white", layout="constrained")
ax.axhline(0, color="#888888", lw=0.6)
for (name, repos, color), shift in zip(groups[1:], (-0.08, 0.08)):
    q = [quartiles(c) for c in changes(repos)]
    xs = [i + shift for i in range(3)]
    ax.vlines(xs, [a for a, _, _ in q], [c for _, _, c in q], color=color, lw=2, alpha=0.45)
    ax.plot(xs, [m for _, m, _ in q], color=color, lw=2, marker="o", ms=8,
            markeredgecolor="white", markeredgewidth=2, label=f"{name}, {len(repos)} repositories")
    for x, (_, m, _) in zip(xs, q):
        ax.annotate(f"{m:+.0f}".replace("-", "\u2212") if m else "0", (x, m), xytext=(8, -11) if shift > 0 else (-8, 11),
                    textcoords="offset points", ha="left" if shift > 0 else "right",
                    va="center", fontsize=9, color="#222222")
ax.set_xticks(range(3), SPANS)
ax.set_xlim(-0.5, 2.5)
ax.tick_params(axis="x", length=0, labelsize=9, colors="#222222")
ax.tick_params(axis="y", labelsize=8, colors="#888888")
ax.set_ylabel("change of the score in a year, points of 10,000", fontsize=8, color="#888888")
ax.grid(axis="y", color="#e5e5e5", lw=0.5)
ax.set_axisbelow(True)
for side in ("top", "right", "left"):
    ax.spines[side].set_visible(False)
ax.spines["bottom"].set_visible(False)
ax.legend(fontsize=9, frameon=False, loc="upper left")
fig.suptitle(f"Yearly change of the score in {len(kept)} popular repositories: median, and the middle half",
             fontsize=12, x=0.01, ha="left", color="#222222")
fig.savefig(CHART, metadata={"Date": None})
