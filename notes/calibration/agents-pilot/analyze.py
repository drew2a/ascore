# /// script
# dependencies = ["matplotlib"]
# ///
"""Reads trees.tsv, prints the yearly change of the score and draws the chart.

Run: uv run analyze.py
"""
import csv
import statistics
from collections import defaultdict
from pathlib import Path

import matplotlib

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
with open(HERE / "trees.tsv") as f:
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
fig.suptitle("Yearly change of the score in 140 popular repositories: median, and the middle half",
             fontsize=12, x=0.01, ha="left", color="#222222")
fig.savefig(CHART, metadata={"Date": None})
