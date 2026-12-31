#!/usr/bin/env python3
"""Prints the six conditions of ../protocol-isolation.md, the old sets, the scale and the correlations.

Usage: conditions.py
It reads results.csv, results-old.csv, listS3.tsv, and deserved.tsv: the direction that each commit of S3 deserves,
written from its diff before the direction of any candidate was seen."""
import csv, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
csv.field_size_limit(10 ** 9)
SAME = 1e-12


def table(name, delimiter=","):
    with open(f"{HERE}/{name}", newline="") as file:
        return list(csv.DictReader(file, delimiter=delimiter))


def change(row, name):
    return float(row[name + "_after"]) - float(row[name + "_before"])


def directions(rows, name):
    changes = [change(r, name) for r in rows]
    return (f"rose {sum(c > SAME for c in changes)}, fell {sum(c < -SAME for c in changes)}, of {len(changes)}, "
            f"largest move {max(map(abs, changes), default=0):.4f}")


def ranks(values):
    return [sum(v < value for v in values) + sum(v == value for v in values) / 2 for value in values]


def correlation(a, b):
    a, b = ranks(a), ranks(b)
    mean_a, mean_b = sum(a) / len(a), sum(b) / len(b)
    below = (sum((x - mean_a) ** 2 for x in a) * sum((y - mean_b) ** 2 for y in b)) ** .5
    return sum((x - mean_a) * (y - mean_b) for x, y in zip(a, b)) / below if below else float("nan")


def quartiles(values):
    values, result = sorted(values), []
    for part in (.25, .5, .75):
        place = part * (len(values) - 1)
        low = int(place)
        result.append(values[low] + (place - low) * (values[min(low + 1, len(values) - 1)] - values[low]))
    return result


def right(row, name, deserved):
    """A move is right when it goes the deserved way. Where neither is deserved, it is right up to 0.01."""
    c = change(row, name)
    return {"up": c > SAME, "down": c < -SAME, "neither": abs(c) <= .01}[deserved[row["after_sha"]]]


if __name__ == "__main__":
    old = [r for r in table("results-old.csv") if r["R_before"] and r["R_after"]]
    for kind in sorted({r["set"] for r in old}):
        print(kind, *(f"{n}: {directions([r for r in old if r['set'] == kind], n)}" for n in "RLP"), sep="\n   ")
    rows = table("results.csv")
    compared = [r for r in rows if r["R_before"] and r["R_after"]]
    sets = {s: [r for r in compared if r["set"] == s] for s in ("E", "B4", "C4", "S3")}
    quiet = [r for r in sets["S3"] if r["changed"] == "0"]
    others = [r for r in sets["S3"] if r["changed"] != "0"]
    deserved = {r["after_sha"]: r["deserved"] for r in table("deserved.tsv", "\t")}
    newest = {}
    for line in open(f"{HERE}/listS3.tsv"):
        newest.setdefault(line.split("\t")[1], line.split("\t")[2])
    trees = [r for r in rows if r["R_after"] and (r["set"] == "C4" or r["set"] == "S3" and newest[r["repository"]] == r["after_sha"])]
    print({s: len(sets[s]) for s in sets}, "compared,", len(trees), "trees for the scale")
    metrics = [c for c in rows[0] if c.endswith("_after") and list(rows[0]).index(c) > list(rows[0]).index("changed")]
    for name in "RLP":
        x = [float(r[name + "_after"]) for r in trees]
        q = quartiles(x)
        print(f"{name}\n  1. C4: {directions(sets['C4'], name)}\n  2. E: {directions(sets['E'], name)}\n  3. B4: {directions(sets['B4'], name)}"
              f"\n  4. S3, needs unchanged: {directions(quiet, name)}, above 0.01: {sum(abs(change(r, name)) > .01 for r in quiet)}"
              f"\n  5. S3, the others: right {sum(right(r, name, deserved) for r in others)} of {len(others)}; with a deserved direction "
              f"{sum(right(r, name, deserved) for r in others if deserved[r['after_sha']] != 'neither')} of {sum(deserved[r['after_sha']] != 'neither' for r in others)}"
              f"\n  6. 0.1 to 0.9: {sum(.1 <= v <= .9 for v in x)} of {len(x)}, quartiles {' '.join(f'{v:.3f}' for v in q)}, distance {q[2] - q[0]:.3f}")
        for column in ["libraries_after", "lines_after", "packages_after", *metrics]:
            pairs = [(v, float(r[column])) for v, r in zip(x, trees) if r[column]]
            if not pairs:
                print(f"     no tree has a value of {column[:-6]}")
                continue
            print(f"     correlation with {column[:-6]}: {correlation(*zip(*pairs)):.2f} ({len(pairs)} trees)")
