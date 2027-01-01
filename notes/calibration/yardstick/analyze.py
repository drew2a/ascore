#!/usr/bin/env python3
"""Compares each part of the score with plain counts, as protocol.md lays down.

Usage: uv run --with numpy --with scipy python analyze.py SCRATCH
Reads reports.jsonl and skipped.tsv next to this script and SCRATCH/edges, writes results.md."""
import gzip, json, os, sys, warnings
from collections import Counter, defaultdict
import numpy as np
from scipy.stats import spearmanr

HERE = os.path.dirname(os.path.abspath(__file__))
SCRATCH = sys.argv[1]
PARTS = "acyclicity modularity coupling fan_out depth main_sequence boundaries dead_code".split()
COUNTS = ["files", "edges"]
BUDGETS = [5, 8, 10, 15, 20, 30]
LANGUAGES = {"typescript": "TypeScript", "python": "Python", "rust": "Rust", "go": "Go"}
PAIRS = [("typescript", "A"), ("typescript", "B"), ("python", "A"), ("rust", "A"), ("go", "A")]
RESAMPLES, SEED = 2000, 113
warnings.filterwarnings("ignore", message="An input array is constant")


def levels(line):
    """Every measure of one tree; None where the tree does not have it."""
    report = line["report"]
    level = {part: report["metrics"][part]["score"] for part in PARTS}
    level |= {"score": report["score"], **{count: report["counts"][count] for count in COUNTS}}
    level["edges per file"] = level["edges"] / level["files"] if level["files"] else None
    name = f"{line['language']}@{line['repository'].replace('/', '__')}@{line['number']}@{line['side']}"
    with gzip.open(f"{SCRATCH}/edges/{name}.json.gz", "rt") as file:
        edges = json.load(file)["edges"]
    imports = Counter(source for source, _ in edges)
    for budget in BUDGETS:
        excess = sum(max(0, count - budget) for count in imports.values())
        level[f"budget {budget}"] = round(1 - excess / len(edges), 6) if edges else None
    reported, computed = level["fan_out"], level["budget 15"]
    if (reported is None) != (computed is None) or reported is not None and abs(reported - computed) >= 5e-6:
        different.append(f"{name}: the report says {reported}, the edges give {computed}")
    return level


def change(pull, measure):
    before, after = pull["before"][measure], pull["after"][measure]
    return None if None in (before, after) else round(after - before, 6)


def compare(cleanups, controls, measure):
    """Items 1 to 4 for one measure; the counts are taken on the same pull requests as the measure."""
    cleanups, controls = ([p for p in group if change(p, measure) is not None] for group in (cleanups, controls))
    if not cleanups or not controls:
        return None
    a, c = ([change(p, measure) for p in group] for group in (cleanups, controls))
    # Drawing with replacement, written as how often each pull request is drawn; the first row is the sample itself.
    rng = np.random.default_rng(SEED)
    draw = lambda n: np.vstack([np.ones(n), rng.multinomial(n, np.full(n, 1 / n), RESAMPLES)])
    drawn_a, drawn_c = draw(len(a)), draw(len(c))

    def separation(name):
        x = np.array([change(p, name) for p in cleanups])[:, None]
        y = np.array([change(p, name) for p in controls])[None, :]
        wins = (x > y) + 0.5 * (x == y)
        return ((drawn_a @ wins) * drawn_c).sum(axis=1) / wins.size

    own = separation(measure)
    result = {"a": a, "c": c, "separation": own[0], "moved": sum(v != 0 for v in a), "raised": sum(v > 0 for v in a)}
    if measure in COUNTS:
        return result | {"separation": max(own[0], 1 - own[0]), "direction": "more" if own[0] >= 0.5 else "fewer"}
    best_count = np.max([np.maximum(s, 1 - s) for s in map(separation, COUNTS)], axis=0)
    gain = own - best_count
    low, high = np.percentile(gain[1:], [2.5, 97.5])
    return result | {"gain": gain[0], "low": low, "high": high}


def verdict(result):
    if not result or result["moved"] < 10:
        return "the set cannot tell"
    return "beats the counts" if result["low"] > 0 else "does not beat the counts"


def table(sentence, header, rows):
    out.extend([sentence, "", "| " + " | ".join(header) + " |", "| " + " | ".join(["---"] * len(header)) + " |"])
    out.extend("| " + " | ".join(map(str, row)) + " |" for row in rows)
    out.append("")


def directions(changes):
    return f"{sum(v > 0 for v in changes)} / {sum(v == 0 for v in changes)} / {sum(v < 0 for v in changes)}"


def comparison_row(measure, result, with_verdict):
    label = f"`{measure}`" if measure in PARTS else measure
    end = [verdict(result) if measure in PARTS else ""] if with_verdict else []
    if not result:
        return [label, "not measured", "", "", "", "", *end]
    share = f"{result['raised']} of {result['moved']}" + (f" ({result['raised'] / result['moved']:.0%})" if result["moved"] else "")
    separation = f"{result['separation']:.3f}" + (f" ({result['direction']})" if measure in COUNTS else "")
    gain = f"{result['gain']:+.3f} [{result['low']:+.3f}, {result['high']:+.3f}]" if "gain" in result else ""
    return [label, directions(result["a"]), directions(result["c"]), separation, gain, share, *end]


def correlation(pairs):
    pairs = [pair for pair in pairs if None not in pair]
    if not pairs:
        return "not measured"
    rho = spearmanr(*zip(*pairs)).statistic if len(pairs) > 2 else np.nan
    return f"{'undefined' if np.isnan(rho) else f'{rho:+.2f}'} ({len(pairs)})"


different, pulls, out = [], defaultdict(dict), []
for line in map(json.loads, open(f"{HERE}/reports.jsonl")):
    pulls[line["language"], line["set"], line["repository"], line["number"]][line["side"]] = levels(line)
if different:
    sys.exit(f"The budget of 15 does not give the reported fan_out on {len(different)} trees:\n" + "\n".join(different))
groups = defaultdict(list)
for key in sorted(pulls):
    groups[key[:2]].append(pulls[key])
everything = [pull for group in groups.values() for pull in group]
skipped = Counter(tuple(line.split("\t")[:2]) for line in open(f"{HERE}/skipped.tsv"))

HEADER = ["Measure", "Clean-ups: raised / same / lowered", "Controls: raised / same / lowered", "Separation",
          "Gain over the counts, 95 % interval", "Clean-ups that moved it and raised it"]
out += ["# Each part of the score beside plain counts: results", "", "Written by `analyze.py`; the terms are defined in `protocol.md`.", ""]
table("How many pull requests were measured and how many were skipped; `skipped.tsv` gives the reasons.",
      ["Language", "Set", "Measured", "Skipped"],
      [[LANGUAGES[language], kind, len(groups[language, kind]), skipped[language, kind]]
       for language in LANGUAGES for kind in "ABC" if groups[language, kind] or skipped[language, kind]])

results = {(pair, measure): compare(groups[pair], groups[pair[0], "C"], measure)
           for pair in PAIRS for measure in [*PARTS, "score", *COUNTS, *(f"budget {b}" for b in BUDGETS)]}
names = [f"{LANGUAGES[language]} {kind}" for language, kind in PAIRS]
out += ["## The verdicts", ""]
table("The verdict for each part on each set of clean-ups against the controls of its language.",
      ["Part", *names], [[f"`{part}`", *(verdict(results[pair, part]) for pair in PAIRS)] for part in PARTS])

out += ["## Direction, separation and gain (items 1 to 4)", ""]
for pair, name in zip(PAIRS, names):
    out += [f"### {name} against C", ""]
    table(f"How each measure changed in the {len(groups[pair])} clean-ups and the {len(groups[pair[0], 'C'])} controls, "
          "and how well the change tells them apart; beside a count stands the direction that suits it.",
          [*HEADER, "Verdict"], [comparison_row(m, results[pair, m], True) for m in [*PARTS, "score", *COUNTS]])

out += ["## How the parts move together (item 5)", ""]
moved = lambda one, two: [(x, y) for p in everything for x, y in [(change(p, one), change(p, two))] if x or y]
table("Rank correlation of the changes of two parts over the pull requests that moved at least one of them, their number in brackets.",
      ["", *(f"`{part}`" for part in PARTS)],
      [[f"`{one}`", *("" if j <= i else correlation(moved(one, two)) for j, two in enumerate(PARTS))] for i, one in enumerate(PARTS[:-1])])

out += ["## How the levels go together (item 6)", ""]
before = lambda one, two: [(p["before"][one], p["before"][two]) for p in everything]
table("Rank correlation of the levels of two parts over the trees before the pull request, the number of trees in brackets.",
      ["", *(f"`{part}`" for part in PARTS)],
      [[f"`{one}`", *("" if j <= i else correlation(before(one, two)) for j, two in enumerate(PARTS))] for i, one in enumerate(PARTS[:-1])])
sizes = [*COUNTS, "edges per file"]
table("Rank correlation of the level of each part with the size of the tree before the pull request.",
      ["", *sizes], [[f"`{part}`", *(correlation(before(part, size)) for size in sizes)] for part in PARTS])

out += ["## The budget of `fan_out` (item 7)", "",
        f"Computed from the edges with a budget of 15, the part gives the reported number to five decimal places on all {2 * len(everything)} trees.", ""]
for pair, name in zip(PAIRS, names):
    out += [f"### {name} against C", ""]
    table("The same columns as above for `fan_out` with each budget of imports per file.", HEADER,
          [comparison_row(f"budget {b}", results[pair, f"budget {b}"], False) for b in BUDGETS])

with open(f"{HERE}/results.md", "w") as file:
    file.write("\n".join(out).rstrip() + "\n")
