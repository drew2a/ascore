# /// script
# dependencies = ["matplotlib"]
# ///
"""Draws the charts of the article beside this file.

The numbers are copied from docs/tooling.md (times on microsoft/vscode) and
notes/similar-tools.md (pull requests that got better). Run: uv run charts.py
"""
from pathlib import Path

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt

matplotlib.rcParams["svg.hashsalt"] = "ascore-article"
matplotlib.rcParams["svg.fonttype"] = "none"
matplotlib.rcParams["font.family"] = "sans-serif"
matplotlib.rcParams["font.sans-serif"] = ["Helvetica", "Arial", "DejaVu Sans"]

HERE = Path(__file__).parent
OURS, OTHERS, INK, QUIET = "#0072B2", "#B8B8B8", "#222222", "#888888"

# Seconds on microsoft/vscode, test files included. For a tool that can check
# cycles alone, that run is the one shown.
SPEED = [
    ("ascore", 0.568), ("fallow", 4.2), ("codeint", 6.0), ("knip", 7.3),
    ("deslop-please", 11.6), ("sentrux", 12.8), ("smackdebt", 15.1),
    ("architect", 48.7), ("madge", 53.7), ("trellis", 67.2),
    ("unknot, 24 GB heap", 95.3), ("skott", 99.0), ("dependency-cruiser", 114.0),
]

# Pull requests of the new set whose title says a cycle was removed, and on
# how many of them each tool's number got better.
BETTER = {
    "TypeScript, 43 pull requests": [
        ("ascore", 27), ("madge", 25), ("sentrux", 24), ("smackdebt", 22),
        ("codeint", 21), ("dependency-cruiser", 20), ("unknot", 19),
        ("fallow", 18), ("deslop-please", 10), ("trellis", 9), ("architect", 8),
    ],
    "Python, 41 pull requests": [
        ("ascore", 18), ("codeint", 11), ("deslop-please", 10), ("smackdebt", 10),
        ("sentrux", 9), ("pyscn", 4), ("archy", 3), ("architect", 0),
    ],
    "Rust, 44 pull requests": [
        ("ascore", 23), ("deslop-please", 22), ("smackdebt", 18), ("codeint", 12),
        ("sentrux", 11), ("architect", 2),
    ],
}


def bars(ax, rows, label, rows_shown=None):
    rows_shown = rows_shown or len(rows)
    names = [n for n, _ in rows]
    values = [v for _, v in rows]
    ax.barh(names, values, height=0.62,
            color=[OURS if n == "ascore" else OTHERS for n in names])
    ax.set_ylim(rows_shown - 0.5, -0.6)
    for i, v in enumerate(values):
        ax.annotate(label(v), (v, i), xytext=(4, 0), textcoords="offset points",
                    va="center", fontsize=9, color=INK)
    ax.tick_params(axis="y", length=0, labelsize=9, colors=INK)
    ax.tick_params(axis="x", labelsize=8, colors=QUIET)
    ax.grid(axis="x", color="#e5e5e5", lw=0.5)
    ax.set_axisbelow(True)
    for side in ("top", "right", "left"):
        ax.spines[side].set_visible(False)
    ax.spines["bottom"].set_color(QUIET)


def save(fig, name):
    fig.savefig(HERE / name, metadata={"Date": None})
    plt.close(fig)


fig, ax = plt.subplots(figsize=(9, 4.6), facecolor="white", layout="constrained")
bars(ax, SPEED, lambda v: f"{v:.2f} s" if v < 1 else f"{v:.1f} s" if v < 20 else f"{v:.0f} s")
ax.set_xlim(0, 125)
ax.set_xlabel("seconds, median of 5 to 20 runs", fontsize=8, color=QUIET)
fig.suptitle("Time to read microsoft/vscode on one laptop, test files included",
             fontsize=12, x=0.01, ha="left", color=INK)
save(fig, "speed-vscode.svg")

fig, axes = plt.subplots(1, 3, figsize=(11, 4.2), facecolor="white", layout="constrained")
for ax, (title, rows) in zip(axes, BETTER.items()):
    bars(ax, rows, str, rows_shown=11)
    ax.set_xlim(0, int(title.split(", ")[1].split()[0]))
    ax.set_title(title, fontsize=10, loc="left", color=INK)
fig.suptitle("Pull requests that removed an import cycle: on how many the tool's number got better",
             fontsize=12, x=0.01, ha="left", color=INK)
save(fig, "removed-cycles.svg")
