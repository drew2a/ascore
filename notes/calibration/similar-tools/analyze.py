#!/usr/bin/env python3
"""Turns the output of measure.py into the tables of protocol.md.

Usage: analyze.py OUTPUT.jsonl ...
       analyze.py --repeat FIRST.jsonl SECOND.jsonl   (two runs of one list)"""
import json, sys
from collections import Counter, defaultdict
from itertools import combinations

LANGUAGES = ("typescript", "python", "rust")
MIN_FILES = 20
OUTCOMES = ("better", "same", "worse", "not read", "exactly same")
# tool: is a higher number better, and the margin. A move is a change by more than the margin.
NUMBERS = {
    "ascore": (True, 25),
    "sentrux": (True, 25),
    "architect": (True, 0.25),
    "archy": (True, 0.0025),
    "pyscn": (True, 0.25),
    "fallow": (True, 0.25),
    # Its report says "sloppiness index N/100 · lower is better", and its JSON "direction": "lower-is-better".
    "trellis": (False, 0.25),
    # Its README, "Grade your own": "The number is the knot index ... Lower is better". The index has no upper
    # end, so there is no scale to take a margin from, and any change is a move.
    "unknot": (False, 0),
}
COUNTERS = ("madge", "dependency-cruiser", "deslop-please", "codeint", "smackdebt")
# tool: the field that gives its direction, and the rule for it.
RULES = {**{tool: ("number", *rule) for tool, rule in NUMBERS.items()}, **{tool: ("cycles", False, 0) for tool in COUNTERS}}


def read(paths):
    """The runs as {(set, language, repository, pull request): {(side, tool): line}}. A pull request not fetched has none."""
    pulls = defaultdict(dict)
    lost = set()
    for path in paths:
        for line in map(json.loads, open(path)):
            pull = (line["set"], line["language"], line["repository"], line["pull_request"])
            if line["status"] == "not fetched":
                lost.add(pull)
            else:
                pulls[pull][line["side"], line["tool"]] = line
    return {pull: {} if pull in lost else pulls[pull] for pull in [*pulls, *(lost - set(pulls))]}


def value(line, field):
    if not line or line["status"] != "ok" or line[field] is None:
        return None
    # A is the best grade, so a later letter is a higher number.
    return ord(line[field]) if field == "grade" else line[field]


def outcome(before, after, higher_is_better, margin):
    if before is None or after is None:
        return "not read"
    # Without the rounding 0.5025 - 0.5 would be more than 0.0025.
    gain = round(after - before, 9) * (1 if higher_is_better else -1)
    return "better" if gain > margin else "worse" if gain < -margin else "same"


def judge(runs, tool, field, higher_is_better, margin):
    before, after = (value(runs.get((side, tool)), field) for side in ("before", "after"))
    return outcome(before, after, higher_is_better, margin), before is not None and before == after


def table(title, pulls, rows):
    print(f"\n{title}\n\n| Tool | Pull requests | Better | Same | Worse | Not read | Exactly same |\n|---|---:|---:|---:|---:|---:|---:|")
    for label, tool, field, higher_is_better, margin in rows:
        counts = Counter()
        for runs in pulls:
            result, exactly_same = judge(runs, tool, field, higher_is_better, margin)
            counts[result] += 1
            counts["exactly same"] += exactly_same
        print(f"| {label} | {len(pulls)} | " + " | ".join(str(counts[o]) for o in OUTCOMES) + " |")


def agreement(pulls):
    ran = {tool for runs in pulls for _, tool in runs}
    print("\n| Tools | Both read | Same way | Both better | Both worse | Both same | Opposite ways | One moved, one stayed |\n|---|---:|---:|---:|---:|---:|---:|---:|")
    # RULES begins with ascore, so its pairs come first.
    for one, other in combinations([tool for tool in RULES if tool in ran], 2):
        pairs = Counter(tuple(judge(runs, tool, *RULES[tool])[0] for tool in (one, other)) for runs in pulls)
        read_by_both = sum(n for pair, n in pairs.items() if "not read" not in pair)
        together = [pairs[way, way] for way in ("better", "worse", "same")]
        opposite = pairs["better", "worse"] + pairs["worse", "better"]
        cells = [read_by_both, sum(together), *together, opposite, read_by_both - sum(together) - opposite]
        print(f"| {one}, {other} | " + " | ".join(map(str, cells)) + " |")


def analyze(paths):
    everything = read(paths)
    for language in LANGUAGES:
        removed_cycles = []
        for kind in "AKC":
            fetched = [runs for pull, runs in everything.items() if pull[:2] == (kind, language) and runs]
            lost = sum(pull[:2] == (kind, language) and not runs for pull, runs in everything.items())
            if not fetched and not lost:
                continue
            pulls = [runs for runs in fetched if min(line["source_files"] for line in runs.values()) >= MIN_FILES]
            if kind != "C":
                removed_cycles += pulls
            print(f"\n## {language}, set {kind}\n\nLeft out: {len(fetched) - len(pulls)} with fewer than {MIN_FILES} source files, {lost} not fetched.")
            ran = {tool for runs in pulls for _, tool in runs}
            rows = [(tool, tool, "number", *rule) for tool, rule in NUMBERS.items() if tool in ran]
            if "unknot" in ran:
                rows.append(("unknot, grade", "unknot", "grade", False, 0))
            rows += [(f"{tool}, cycles", tool, "cycles", False, 0) for tool in COUNTERS if tool in ran]
            table("The tool's number:", pulls, rows)
            also = [tool for tool in NUMBERS if any(line["tool"] == tool and line["cycles"] is not None for runs in pulls for line in runs.values())]
            table("The count of cycles, where a tool with a number gives one too:", pulls, [(tool, tool, "cycles", False, 0) for tool in also])
            if kind == "K":
                # Ten cases are few enough to read one by one, and the first of them is expected to get worse.
                shown = [tool for tool in RULES if tool in ran]
                print("\nEach reference case:\n\n| Case | " + " | ".join(shown) + " |\n|---|" + "---|" * len(shown))
                for pull, runs in everything.items():
                    if pull[:2] == (kind, language) and runs in pulls:
                        print(f"| {pull[2]} | " + " | ".join(judge(runs, tool, *RULES[tool])[0] for tool in shown) + " |")
        if removed_cycles:
            print(f"\n## {language}, do the tools agree? Sets A and K")
            agreement(removed_cycles)


def repeat(first, second):
    first, second = ({(*pull, *run): line for pull, runs in read([path]).items() for run, line in runs.items()} for path in (first, second))
    print("| Tool | Trees | Number differs | Largest difference | Cycles differ | Largest difference | Read in one run only |\n|---|---:|---:|---:|---:|---:|---:|")
    for tool in [*NUMBERS, *COUNTERS]:
        trees = [(first[key], second[key]) for key in first if key[-1] == tool and key in second]
        if not trees:
            continue
        cells = []
        for field in ("number", "cycles"):
            values = [(value(a, field), value(b, field)) for a, b in trees]
            moves = [abs(a - b) for a, b in values if None not in (a, b) and a != b]
            cells += [len(moves), f"{max(moves, default=0):g}"]
        print(f"| {tool} | {len(trees)} | " + " | ".join(map(str, cells)) + f" | {sum((a['status'] == 'ok') != (b['status'] == 'ok') for a, b in trees)} |")


if sys.argv[1] == "--repeat":
    repeat(*sys.argv[2:])
else:
    analyze(sys.argv[1:])
