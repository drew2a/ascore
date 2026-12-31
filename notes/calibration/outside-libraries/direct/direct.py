#!/usr/bin/env python3
"""Prints the candidates RK, RF, PK and PF of a Go tree, as ../protocol-direct.md defines them.

Usage: direct.py DIRECTORY [--packages]   (--packages adds the files and the imported libraries of every package)"""
import json, os, sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "isolation"))
from isolation import GENERATED, isolation, skipped

G = {"R": lambda d: 1 / (1 + d), "P": lambda d: float(d == 0)}
CANDIDATES = ("RK", "RF", "PK", "PF")


def values(packages):
    """The candidates of packages given as pairs of the number of files and the number of libraries."""
    result = {}
    for name in CANDIDATES:
        pairs = [(files if name[1] == "F" else 1, G[name[0]](d)) for files, d in packages]
        total = sum(weight for weight, _ in pairs)
        result[name] = sum(weight * value for weight, value in pairs) / total if total else None
    return result


def counted(directory):
    return sorted(n for n in os.listdir(directory) if n.endswith(".go") and not skipped(n) and not GENERATED.search(n)
                  and not os.path.islink(os.path.join(directory, n)) and os.path.isfile(os.path.join(directory, n)))


def direct(root, packages=False):
    tree = isolation(root, packages=True)
    own = {d: {"files": len(counted(os.path.join(root, d))), "imports": p["imports"]} for d, p in tree["per_package"].items()}
    pairs = [(p["files"], len(p["imports"])) for p in own.values()]
    report = values(pairs)
    report.update({"packages": len(own), "files": sum(f for f, _ in pairs), "libraries": tree["libraries"],
                   "d_mean": sum(d for _, d in pairs) / len(pairs) if pairs else None, "go_files": tree["go_files"]})
    if packages:
        report["per_package"] = own
    return report


if __name__ == "__main__":
    print(json.dumps(direct(sys.argv[1], "--packages" in sys.argv), indent=1))
