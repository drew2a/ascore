#!/usr/bin/env python3
"""Prints the numbers behind the section "What speaks against the measure" of results.md.

Usage: objections.py SCRATCH
It reads results.csv and the reports that measure.py left in SCRATCH/reports. Nothing here is a candidate or a condition."""
import csv, json, os, re, statistics, sys
from concurrent.futures import ProcessPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import decay
from decay import values
from surgery import hub, newest_trees, wrapper

SAME = 1e-12
ASIDE = re.compile(r"(^|/)_?(examples?|samples?|demos?|tests?|e2e|integration|testutils?|testing|hack|tools|scripts|mocks?|fakes?|benchmarks?)(/|$)")


def graphs(row):
    with open(f"{sys.argv[1]}/reports-decay/{row['set']}-{row['repository'].replace('/', '_')}-{row['number']}.json") as file:
        return [({p: v["imports"] for p, v in side["per_package"].items()}, {p: v["uses"] for p, v in side["per_package"].items()}) for side in json.load(file)[1:3]]


def users_at(uses, p, users):
    """How many packages reach p, by the number of steps."""
    seen, level, sizes = {p}, [p], []
    while level:
        sizes.append(len(level))
        level = list({u for q in level for u in users[q]} - seen)
        seen.update(level)
    return sizes


def tree(row):
    imports, uses = graphs(row)[1]
    before, n = values(imports, uses), len(imports)
    libraries = len(set().union(*imports.values()))
    users = {p: [] for p in imports}
    for p in uses:
        for q in uses[p]:
            users[q].append(p)
    weight = {p: sum(size * .25 ** step for step, size in enumerate(users_at(uses, p, users))) for p in imports}
    result = {"repository": row["repository"], "packages": n, "libraries": libraries, "H25": before["H25"]}
    # A new library in one package raises Q25 when its column is below the mean column.
    mean = (1 - before["Q25"]) ** 2
    result["pays"] = sum(weight[p] / n < mean for p in imports) / n
    result["deciding"] = max(((values({**imports, p: []}, uses)["H25"] - before["H25"], p, len(imports[p]), len(users[p]))
                              for p in sorted(imports, key=lambda p: -weight[p] * len(imports[p]))[:40] if imports[p]), default=None)
    result["single"] = max(((values({**imports, p: [k for k in imports[p] if k != l]}, uses)["H25"] - before["H25"], p, l, len(imports[p]))
                            for p in sorted((p for p in imports if imports[p]), key=lambda p: (len(imports[p]), -weight[p]))[:60] for l in imports[p][:3]), default=None)
    # A package that only forwards, put before the package with the largest exposure of its users.
    busy = max((p for p in imports if users[p]), key=lambda p: (weight[p] - 1) * len(imports[p]), default=None)
    if busy and imports[busy]:
        result["forward"] = values({**imports, "forward": []}, {**{p: ["forward" if q == busy else q for q in uses[p]] for p in uses}, "forward": [busy]})["H25"] - before["H25"]
    real = wrapper(imports, uses)
    if real:
        result["wrapper"] = values(*real[0])["H25"] - before["H25"]
        result["k"] = real[2]
    for name in ("H25", "H50"):
        result["wrap " + name] = [0, 0, 0, 0]
    for library in sorted(set().union(*imports.values())):
        k = sum(library in v for v in imports.values())
        made = ({**{p: [l for l in v if l != library] for p, v in imports.items()}, "new": [library]},
                {**{p: [*uses[p], "new"] if library in imports[p] else uses[p] for p in uses}, "new": []})
        after = values(*made)
        for name in ("H25", "H50"):
            part = result["wrap " + name]
            part[0 if k == 1 else 2] += after[name] > before[name] + SAME
            part[1 if k == 1 else 3] += 1
    kept = {p for p in imports if not ASIDE.search(p)}
    result["aside"] = values({p: imports[p] for p in kept}, {p: [q for q in uses[p] if q in kept] for p in kept})["H25"] if kept else None
    return result


def sweep(alpha):
    """The counts of conditions 2 to 5 with another alpha, to see whether the choice of alpha is what failed."""
    decay.ALPHA = {"25": alpha}
    decay.NAMES = ("H25", "Q25")
    with open(f"{HERE}/results.csv", newline="") as file:
        rows = list(csv.DictReader(file))
    isolated = {tuple(line.split("\t")[:2]) for line in open(f"{HERE}/isolated.tsv") if line.endswith("yes\n")}
    deserved = {line.split("\t")[0]: line.split("\t")[1] for line in open(f"{HERE}/deserved.tsv")}
    count = {}
    for row in rows:
        directed = row["after_sha"] in deserved and deserved[row["after_sha"]] != "neither"
        if row["set"] == "C6" or row["set"] == "S5" and not directed:
            continue
        b, a = (values(*g) for g in graphs(row))
        for name in decay.NAMES:
            change = a[name] - b[name]
            if row["set"] == "S5":
                keys = ["S5"]
                change = change if deserved[row["after_sha"]] == "up" else -change
            else:
                keys = [row["set"]] + ["isolated"] * ((row["repository"], row["number"]) in isolated)
            for key in keys:
                part = count.setdefault((name, key), [0, 0, 0])
                part[0] += change > SAME
                part[1] += change < -SAME
                part[2] += 1
    for row in newest_trees():
        graph = graphs(row)[1]
        before = values(*graph)
        for key, made in (("hub", hub(*graph) if any(graph[0].values()) else None), ("wrapper", (wrapper(*graph) or [None])[0])):
            if made:
                after = values(*made)
                for name in decay.NAMES:
                    part = count.setdefault((name, key), [0, 0, 0])
                    part[0] += after[name] > before[name] + SAME
                    part[1] += after[name] < before[name] - SAME
                    part[2] += 1
    return alpha, count


if __name__ == "__main__":
    with ProcessPoolExecutor(8) as pool:
        trees = list(pool.map(tree, newest_trees()))
        print("rises, falls and all, by alpha (S5: right, wrong and all of the commits with a direction)")
        for alpha, count in pool.map(sweep, [i / 20 for i in range(21)]):
            for name in ("H25", "Q25"):
                print(f"  {name[0]} {alpha:.2f} " + ", ".join(f"{key} {'/'.join(map(str, count[name, key]))}" for key in ("E3", "isolated", "B6", "hub", "wrapper", "S5")))
    half = lambda name: statistics.median(t[name] for t in trees if t.get(name) is not None)
    print(f"a new library in one package raises Q25: median share of the packages {half('pays'):.2f}, trees with more than half {sum(t['pays'] > .5 for t in trees)} of {len(trees)}")
    forward = [t for t in trees if "forward" in t]
    print(f"a forwarding package raises H25 in {sum(t['forward'] > SAME for t in forward)} of {len(forward)}, median {half('forward'):+.4f}; the wrapper of G, median {half('wrapper'):+.4f}; "
          f"forwarding pays more than the wrapper in {sum(t['forward'] > t['wrapper'] for t in forward if 'wrapper' in t)} of {sum('wrapper' in t for t in forward)}")
    print(f"importers of the wrapped library in G, median {half('k')}")
    for name in ("H25", "H50"):
        parts = [sum(t["wrap " + name][i] for t in trees) for i in range(4)]
        print(f"every library of every tree behind a wrapper, {name}: with one importer rises {parts[0]} of {parts[1]}, with more {parts[2]} of {parts[3]}")
    deciding = sorted((t for t in trees if t["deciding"]), key=lambda t: -t["deciding"][0])
    print(f"the package whose own libraries weigh most, median gain without them {statistics.median(t['deciding'][0] for t in deciding):.4f}, above 0.05 in {sum(t['deciding'][0] > .05 for t in deciding)}")
    for t in deciding:
        print(f"  {t['repository']} {t['packages']} packages, H25 {t['H25']:.3f}: {t['deciding'][1]} with {t['deciding'][2]} libraries and {t['deciding'][3]} direct users {t['deciding'][0]:+.4f}")
    print("the single import whose loss pays most")
    for t in sorted((t for t in trees if t["single"]), key=lambda t: -t["single"][0]):
        print(f"  {t['repository']}: {t['single'][1]} gives up {t['single'][2]}, one of {t['single'][3]}: {t['single'][0]:+.4f}")
    print("without examples, tests and tools")
    for t in sorted((t for t in trees if t["aside"] is not None), key=lambda t: -abs(t["aside"] - t["H25"]))[:12]:
        print(f"  {t['repository']}: {t['H25']:.3f} to {t['aside']:.3f}")
