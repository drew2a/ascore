#!/usr/bin/env python3
"""Prints the six conditions of ../protocol-decay.md, the scale and the correlations.

Usage: conditions.py [old]
It reads results-old.csv, or results.csv, isolated.tsv, listS5.tsv, surgery.csv, and deserved.tsv: the direction that each
commit of S5 deserves, written from its diff before the direction of any candidate was seen."""
import csv, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from decay import NAMES
from surgery import newest_trees

sys.path.insert(0, os.path.join(HERE, "..", "isolation"))
from conditions import SAME, change, correlation, directions, quartiles, right


def table(name, delimiter=","):
    with open(f"{HERE}/{name}", newline="") as file:
        return list(csv.DictReader(file, delimiter=delimiter))


if __name__ == "__main__":
    if "old" in sys.argv:
        rows = table("results-old.csv")
        for kind in ("E2", "B5", "C5"):
            print(kind, *(f"{n}: {directions([r for r in rows if r['set'] == kind], n)}" for n in NAMES), sep="\n   ")
        for r in rows:
            if r["set"] not in ("E2", "B5", "C5"):
                print(r["repository"], r["number"], *(f"{n} {float(r[n + '_before']):.3f} to {float(r[n + '_after']):.3f}" for n in NAMES))
        sys.exit()
    rows = table("results.csv")
    sets = {s: [r for r in rows if r["set"] == s] for s in ("E3", "B6", "C6")}
    isolated = {(r["repository"], r["number"]) for r in table("isolated.tsv", "\t") if r["isolated"] == "yes"}
    deserved = {r["after_sha"]: r["deserved"] for r in table("deserved.tsv", "\t")}
    commits = [r for r in rows if r["after_sha"] in deserved]
    trees, made = newest_trees(), table("surgery.csv")
    print({s: len(sets[s]) for s in sets}, len(commits), "commits of S5,", len(trees), "trees for the scale")
    for n in NAMES:
        x = [float(r[n + "_after"]) for r in trees]
        q = quartiles(x)
        print(f"{n}\n  1. C6: {directions(sets['C6'], n)}\n  2. E3: {directions(sets['E3'], n)}"
              f"\n     isolated: {directions([r for r in sets['E3'] if (r['repository'], r['number']) in isolated], n)}"
              f"\n  3. B6: {directions(sets['B6'], n)}")
        for kind in ("hub", "wrapper"):
            print(f"  4. {kind}: {directions([r for r in made if r['change'] == kind], n)}")
        print("  5. S5: " + ", ".join(f"{way} right {sum(right(r, n, deserved) for r in part)} of {len(part)}" for way, part in
                                     [("all", commits)] + [(w, [r for r in commits if deserved[r["after_sha"]] == w]) for w in ("up", "down", "neither")])
              + f"\n  6. 0.1 to 0.9: {sum(.1 <= v <= .9 for v in x)} of {len(x)}, quartiles {' '.join(f'{v:.3f}' for v in q)}, distance {q[2] - q[0]:.3f}")
        for column in ["libraries_after", "packages_after", *list(rows[0])[list(rows[0]).index("gone_packages") + 1:]]:
            pairs = [(v, float(r[column])) for v, r in zip(x, trees) if r[column]]
            if pairs:
                print(f"     correlation with {column[:-6]}: {correlation(*zip(*pairs)):.2f} ({len(pairs)} trees)")
