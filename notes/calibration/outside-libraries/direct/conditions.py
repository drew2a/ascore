#!/usr/bin/env python3
"""Prints the sets of stage 1, the six conditions of ../protocol-direct.md, the scale and the correlations.

Usage: conditions.py [stage1]
It reads results-stage1.csv, or results.csv, listS4.tsv, and deserved.tsv: the direction that each commit of S4 deserves,
written from its diff before the direction of any candidate was seen."""
import csv, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "isolation"))
from conditions import SAME, change, correlation, directions, quartiles, right
from direct import CANDIDATES


def table(name, delimiter=","):
    with open(f"{HERE}/{name}", newline="") as file:
        return list(csv.DictReader(file, delimiter=delimiter))


if __name__ == "__main__":
    if "stage1" in sys.argv:
        rows = [r for r in table("results-stage1.csv") if r["RK_before"] and r["RK_after"]]
        for kind in ("E", "B4", "C4", "S3"):
            print(kind, *(f"{n}: {directions([r for r in rows if r['set'] == kind], n)}" for n in CANDIDATES), sep="\n   ")
        for r in rows:
            if r["set"] not in ("E", "B4", "C4", "S3"):
                print(r["repository"], r["number"], *(f"{n} {float(r[n + '_before']):.4f} to {float(r[n + '_after']):.4f}" for n in CANDIDATES))
        sys.exit()
    rows = table("results.csv")
    compared = [r for r in rows if r["RK_before"] and r["RK_after"]]
    sets = {s: [r for r in compared if r["set"] == s] for s in ("E2", "B5", "C5", "S4")}
    others = [r for r in sets["S4"] if r["d_changed"] != "0"]
    quiet = [r for r in sets["S4"] if r["d_changed"] == "0" and r["come_or_go"] == "0"]
    moved = [r for r in sets["S4"] if r["d_changed"] == "0" and r["come_or_go"] != "0"]
    deserved = {r["after_sha"]: r["deserved"] for r in table("deserved.tsv", "\t")}
    newest = {}
    for line in open(f"{HERE}/listS4.tsv"):
        newest.setdefault(line.split("\t")[1], line.split("\t")[2])
    trees = [r for r in rows if r["RK_after"] and (r["set"] == "C5" or r["set"] == "S4" and newest[r["repository"]] == r["after_sha"])]
    print({s: len(sets[s]) for s in sets}, "compared,", len(trees), "trees for the scale")
    metrics = list(rows[0])[list(rows[0]).index("come_or_go") + 1:]
    for name in CANDIDATES:
        x = [float(r[name + "_after"]) for r in trees]
        q = quartiles(x)
        directed = [r for r in others if deserved[r["after_sha"]] != "neither"]
        print(f"{name}\n  1. C5: {directions(sets['C5'], name)}\n  2. E2: {directions(sets['E2'], name)}\n  3. B5: {directions(sets['B5'], name)}"
              f"\n  4. S4, no d changes, same packages: {directions(quiet, name)}\n     packages come or go: {directions(moved, name)}, "
              f"above 0.01: {sum(abs(change(r, name)) > .01 for r in moved)}"
              f"\n  5. S4, the others: right {sum(right(r, name, deserved) for r in others)} of {len(others)}; with a deserved direction "
              f"{sum(right(r, name, deserved) for r in directed)} of {len(directed)}"
              f"\n  6. 0.1 to 0.9: {sum(.1 <= v <= .9 for v in x)} of {len(x)}, quartiles {' '.join(f'{v:.3f}' for v in q)}, distance {q[2] - q[0]:.3f}")
        for column in ["libraries_after", "packages_after", "files_after", *metrics]:
            pairs = [(v, float(r[column])) for v, r in zip(x, trees) if r[column]]
            if pairs:
                print(f"     correlation with {column[:-6]}: {correlation(*zip(*pairs)):.2f} ({len(pairs)} trees)")
