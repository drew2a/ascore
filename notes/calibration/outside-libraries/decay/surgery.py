#!/usr/bin/env python3
"""Makes the hub and the wrapper of set G on real graphs, as ../protocol-decay.md defines them, and writes surgery.csv.

Usage: surgery.py SCRATCH
It reads results.csv and the reports that measure.py left in SCRATCH/reports. The tree is the one after the pull request
in C6 and the newest commit in S5."""
import csv, json, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from decay import NAMES, values

NEW = "a new package"


def hub(imports, uses):
    """A new package imports every library, and every import of a library becomes an import of that package."""
    changed = {p: [*uses[p], NEW] if imports[p] else uses[p] for p in imports}
    return {**{p: [] for p in imports}, NEW: sorted(set().union(*imports.values()))}, {**changed, NEW: []}


def wrapper(imports, uses, at_least=2):
    """The library with the most importers goes behind a new package. None when it has too few importers."""
    libraries = sorted(set().union(*imports.values()))
    count = {l: sum(l in imports[p] for p in imports) for l in libraries}
    library = max(libraries, key=count.get, default=None)
    if library is None or count[library] < at_least:
        return None
    return ({**{p: [l for l in imports[p] if l != library] for p in imports}, NEW: [library]},
            {**{p: [*uses[p], NEW] if library in imports[p] else uses[p] for p in imports}, NEW: []}), library, count[library]


def newest_trees():
    """One row of results.csv for each repository of C6 and S5."""
    first = {}
    for line in open(f"{HERE}/listS5.tsv"):
        first.setdefault(line.split("\t")[1], line.split("\t")[2])
    with open(f"{HERE}/results.csv", newline="") as file:
        return [r for r in csv.DictReader(file) if r["H25_after"] and (r["set"] == "C6" or first.get(r["repository"]) == r["after_sha"])]


if __name__ == "__main__":
    with open(f"{HERE}/surgery.csv", "w", newline="") as file:
        table = csv.writer(file, lineterminator="\n")
        table.writerow(["change", "set", "repository", "sha", "packages", "libraries", "library", "importers",
                        *[f"{n}_{side}" for n in NAMES for side in ("before", "after")]])
        for r in newest_trees():
            path = f"{sys.argv[1]}/reports-decay/{r['set']}-{r['repository'].replace('/', '_')}-{r['number']}.json"
            with open(path) as report:
                tree = json.load(report)[2]["per_package"]
            imports, uses = {p: v["imports"] for p, v in tree.items()}, {p: v["uses"] for p, v in tree.items()}
            before, wrapped = values(imports, uses), wrapper(imports, uses)
            made = [("hub", hub(imports, uses), "", "")] if any(imports.values()) else []
            made += [("wrapper", *wrapped)] if wrapped else []
            for change, graph, library, importers in made:
                after = values(*graph)
                table.writerow([change, r["set"], r["repository"], r["after_sha"], len(imports), r["libraries_after"], library, importers,
                                *[side[n] for n in NAMES for side in (before, after)]])
