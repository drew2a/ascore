#!/usr/bin/env python3
"""Prints the candidates H25, H50, Q25 and Q50 of a Go tree and the ends alpha 0 and alpha 1, as ../protocol-decay.md defines them.

Usage: decay.py DIRECTORY [--packages]   (--packages adds the imported libraries and packages of every package)"""
import json, math, os, sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "isolation"))
from isolation import isolation

ALPHA = {"25": 1 / 4, "50": 1 / 2, "0": 0.0, "1": 1.0}
CANDIDATES = ("H25", "H50", "Q25", "Q50")
NAMES = CANDIDATES + ("H0", "H1", "Q0", "Q1")


def distances(imports, uses):
    """For every package, how many libraries are at each distance: {package: {distance: libraries}}."""
    users, importers = {p: [] for p in imports}, {}
    for p in imports:
        for q in uses[p]:
            users[q].append(p)
        for library in imports[p]:
            importers.setdefault(library, []).append(p)
    counts = {p: {} for p in imports}
    for reached in importers.values():
        seen, distance = set(reached), 1
        while reached:
            for p in reached:
                counts[p][distance] = counts[p].get(distance, 0) + 1
            distance += 1
            reached = list({p for q in reached for p in users[q]} - seen)
            seen.update(reached)
    return counts


def values(imports, uses):
    """The candidates and the ends for a graph: the libraries and the packages that each package imports."""
    counts, libraries = distances(imports, uses), len(set().union(*imports.values()))
    result = {}
    for end, alpha in ALPHA.items():
        e = [math.fsum(n * alpha ** (d - 1) for d, n in sorted(c.items())) for c in counts.values()]
        result["H" + end] = math.fsum(1 / (1 + v) for v in e) / len(e) if e else None
        result["Q" + end] = (1 - math.sqrt(math.fsum(e) / (len(e) * libraries)) if libraries else 1.0) if e else None
    return {name: result[name] for name in NAMES}


def decay(root, packages=False):
    tree = isolation(root, packages=True)
    imports = {d: p["imports"] for d, p in tree["per_package"].items()}
    uses = {d: p["uses"] for d, p in tree["per_package"].items()}
    report = values(imports, uses)
    report.update({"packages": len(imports), "libraries": tree["libraries"], "go_files": tree["go_files"]})
    if packages:
        report["per_package"] = {d: {"imports": imports[d], "uses": uses[d]} for d in imports}
    return report


if __name__ == "__main__":
    print(json.dumps(decay(sys.argv[1], "--packages" in sys.argv), indent=1))
