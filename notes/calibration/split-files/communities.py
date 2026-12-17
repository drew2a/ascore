"""A softer rule: groups that are joined weakly instead of not at all.
The graph of the file's declarations is cut by the Louvain method (networkx).
Usage: communities.py <scratch folder> <year or prs> <half>
Questions: does the modularity of the best cut point at split files, and does
the cut agree with the real one? The rivals are the length of the file and a
cut by the order of the declarations in the source."""
import collections, itertools, math, multiprocessing, statistics, sys

import networkx as nx

import analyze
from rule import Tree, load, rand_index, splits


def graph(tree, path, co_use, inside):
    decls = tree.facts[path]["decls"]
    owner = {n: i for i, d in enumerate(decls) for n in d["names"]}
    g = nx.Graph()
    g.add_nodes_from({owner[n] for n in owner})

    def add(a, b, w):
        if a != b:
            g.add_edge(a, b, weight=g.get_edge_data(a, b, {"weight": 0})["weight"] + w)

    if co_use:
        for importer, names in tree.takes[path].items():
            nodes = sorted({owner[n] for n in names if n in owner})
            if not tree.facts[importer]["test"] and 1 < len(nodes) <= 40:
                for a, b in itertools.combinations(nodes, 2):
                    add(a, b, 1 / (len(nodes) - 1))
    if inside:
        popular = collections.Counter(owner[n] for d in decls for n in set(d["uses"]) if n in owner)
        for i, d in enumerate(decls):
            if d["kind"] == "code":
                continue
            for n in d["uses"]:
                if n in owner:
                    add(owner[d["names"][0]], owner[n], 1 / math.sqrt(popular[owner[n]]))
    return g, owner


def cut(g):
    if not g.number_of_edges():
        return None, 0.0
    parts = nx.community.louvain_communities(g, seed=0)
    return {node: i for i, part in enumerate(parts) for node in part}, nx.community.modularity(g, parts)


def by_order(truth, decls, owner):
    """The same number of parts as in truth, cut by position."""
    names = sorted((n for n in truth if n in owner), key=lambda n: decls[owner[n]]["start"])
    parts = len(set(truth.values()))
    return {n: i * parts // len(names) for i, n in enumerate(names)}


def window(job):
    repo, date, old, new = job
    a, b = Tree(load(old)), Tree(load(new))
    truth, rows = splits(a, b), []
    for f in a.files():
        path = f["path"]
        if len(a.declared[path]) < 4 or len(a.declared[path]) > 400:
            continue
        real = truth.get(path)
        row = {"repo": repo, "date": date, "path": path, "declared": len(a.declared[path]), "lines": f["lines"],
               "split": real is not None}
        for label, options in (("both", (True, True)), ("co-use", (True, False)), ("inside", (False, True))):
            if label != "both" and not real:
                continue
            g, owner = graph(a, path, *options)
            part, quality = cut(g)
            row[label] = quality
            if real:
                row["cut " + label] = rand_index(real, {n: part[i] for n, i in owner.items()}) if part else 0.0
        if real:
            row["cut order"] = rand_index(real, by_order(real, a.facts[path]["decls"], owner))
            row["cut groups"] = rand_index(real, f["group_of"])
        rows.append(row)
    return rows


if __name__ == "__main__":
    with multiprocessing.get_context("fork").Pool(6) as pool:
        rows = [r for part in pool.imap_unordered(window, list(analyze.jobs()), chunksize=4) for r in part]
    rows.sort(key=lambda r: (r["repo"], r["date"], r["path"]))
    print(f"eligible {len(rows)}, split {sum(r['split'] for r in rows)}")
    for label, score in (("declarations", lambda r: r["declared"]), ("lines", lambda r: r["lines"]),
                         ("modularity", lambda r: r["both"])):
        print(f"  area {label:14} {analyze.area(rows, score):.3f}")
    for top in (0.4, 0.5, 0.6, 0.7):
        analyze.line(f"modularity of {top}", [{**r, "rand": r.get("cut both")} for r in rows], lambda r: r["both"] >= top)
    real = [r for r in rows if r["split"]]
    for least in (4, 12):
        part = [r for r in real if r["declared"] >= least]
        print(f"the cut, files of {least} declarations and more: {len(part)}")
        for label in ("groups", "both", "co-use", "inside", "order"):
            found = [r["cut " + label] for r in part]
            print(f"  {label:8} median {statistics.median(found):.2f}  mean {statistics.mean(found):.2f}  over 0.3: {sum(x > 0.3 for x in found)}")
