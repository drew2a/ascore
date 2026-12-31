#!/usr/bin/env python3
"""Prints the six candidates of a Go tree, as ../protocol-exposure.md defines them.

Usage: exposure.py DIRECTORY [--packages]   (--packages adds needed and carried of every package)"""
import json, math, os, sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "excess"))
from excess import excess

FUNCTIONS = {"R": lambda e: 1 / (1 + e), "L": lambda e: 1 / (1 + math.log2(1 + e))}
WEIGHTS = {"0": 0, "25": 1 / 4, "50": 1 / 2}
CANDIDATES = {f + w: (FUNCTIONS[f], WEIGHTS[w]) for f in "RL" for w in WEIGHTS}


def exposure(root, packages=False):
    tree = excess(root, packages=True)
    pairs = {d: (p["needed"], len(tree["per_module"][p["module"]]["carried"])) for d, p in tree["per_package"].items()}
    report = {name: sum(g(n + w * (c - n)) for n, c in pairs.values()) / len(pairs) if pairs else None
              for name, (g, w) in CANDIDATES.items()}
    report.update({"packages": len(pairs), "modules": tree["modules"], "libraries": tree["libraries"],
                   "needed": sum(n for n, _ in pairs.values()), "carried": sum(c for _, c in pairs.values()),
                   "go_files": tree["go_files"]})
    if packages:
        report["per_package"] = {d: {**p, "carried": pairs[d][1]} for d, p in tree["per_package"].items()}
        report["per_module"] = tree["per_module"]
    return report


if __name__ == "__main__":
    print(json.dumps(exposure(sys.argv[1], "--packages" in sys.argv), indent=1))
