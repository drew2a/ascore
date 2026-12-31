#!/usr/bin/env python3
"""Prints the six conditions of ../protocol-exposure.md, the scale and the correlations.

Usage: conditions.py
It reads results.csv, results-old.csv, listS2.tsv, and deserved.tsv: the direction that each commit of S2 deserves,
written from its diff before the direction of any candidate was seen."""
import csv, math, os

HERE = os.path.dirname(os.path.abspath(__file__))
CANDIDATES = "R0 R25 R50 L0 L25 L50".split()
SAME = 1e-12


def table(name, delimiter=","):
    with open(f"{HERE}/{name}", newline="") as file:
        return list(csv.DictReader(file, delimiter=delimiter))


def change(row, name):
    return float(row[name + "_after"]) - float(row[name + "_before"])


def directions(rows, name):
    changes = [change(r, name) for r in rows]
    return f"rose {sum(c > SAME for c in changes)}, fell {sum(c < -SAME for c in changes)}, of {len(changes)}"


def ranks(values):
    return [sum(v < value for v in values) + sum(v == value for v in values) / 2 for value in values]


def correlation(a, b):
    a, b = ranks(a), ranks(b)
    mean_a, mean_b = sum(a) / len(a), sum(b) / len(b)
    return sum((x - mean_a) * (y - mean_b) for x, y in zip(a, b)) / math.sqrt(
        sum((x - mean_a) ** 2 for x in a) * sum((y - mean_b) ** 2 for y in b))


def quartiles(values):
    values, result = sorted(values), []
    for part in (.25, .5, .75):
        place = part * (len(values) - 1)
        low = int(place)
        result.append(values[low] + (place - low) * (values[min(low + 1, len(values) - 1)] - values[low]))
    return result


rows = table("results.csv")
compared = [r for r in rows if r["R0_before"] and r["R0_after"]]
sets = {s: [r for r in compared if r["set"] == s] for s in ("A3", "B3", "C3", "S2")}
more = [r for r in sets["A3"] if int(r["go_mod_after"]) > int(r["go_mod_before"])]
old = [r for r in table("results-old.csv") if r["set"] == "D"]
split = [r for r in old if r["after_sha"].startswith("a0dfb23a")]
deserved = {r["after_sha"]: r["deserved"] for r in table("deserved.tsv", "\t")}
newest = {}
for line in open(f"{HERE}/listS2.tsv"):
    newest.setdefault(line.split("\t")[1], line.split("\t")[2])
# One tree of each repository.
trees = [r for r in rows if r["R0_after"] and (r["set"] == "C3" or r["set"] == "S2" and newest[r["repository"]] == r["after_sha"])]
print({s: len(sets[s]) for s in sets}, "compared,", len(trees), "trees for the scale")
for name in CANDIDATES:
    s2 = sets["S2"]
    moved = [r for r in s2 if abs(change(r, name)) > SAME]
    right = sum(deserved[r["after_sha"]] == ("up" if change(r, name) > 0 else "down") for r in moved)
    x = [float(r[name + "_after"]) for r in trees]
    measured = [(v, float(r["coupling_after"])) for v, r in zip(x, trees) if r["coupling_after"]]
    print(f"{name}\n  1. C3: {directions(sets['C3'], name)}\n  2. A3: {directions(more, name)}"
          f"\n  3. B3: {directions(sets['B3'], name)}"
          f"\n  4. D: a0dfb23a {change(split[0], name):+.4f}, all: {directions(old, name)}"
          f"\n  5. S2: below 0.01 {sum(abs(change(r, name)) < .01 for r in s2)} of {len(s2)}, moved {len(moved)}, right {right}"
          f"\n  6. 0.1 to 0.9: {sum(.1 <= v <= .9 for v in x)} of {len(x)}, quartiles {' '.join(f'{q:.3f}' for q in quartiles(x))}"
          f"\n     correlation with libraries {correlation(x, [int(r['libraries_after']) for r in trees]):.2f}, packages "
          f"{correlation(x, [int(r['packages_after']) for r in trees]):.2f}, coupling {correlation(*zip(*measured)):.2f} ({len(measured)} trees)")
