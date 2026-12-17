"""Chosen after the second half was opened: is the soft rule's 1.84 real?
Finer classes of size, size by lines, every repository left out in turn.
Usage: robust.py <scratch folder> year <half>"""
import collections, json, multiprocessing, os

import analyze, communities

if __name__ == "__main__":
    with multiprocessing.get_context("fork").Pool(6) as pool:
        rows = [r for part in pool.imap_unordered(communities.window, list(analyze.jobs()), chunksize=4) for r in part]
    strict = []
    analyze.VARIANTS = {"main": {}}
    with multiprocessing.get_context("fork").Pool(6) as pool:
        strict = {(r["repo"], r["date"], r["path"]): r for part in pool.imap_unordered(analyze.window, list(analyze.jobs()), chunksize=4) for r in part}
    for r in rows:
        r["groups"] = strict[r["repo"], r["date"], r["path"]]["groups"]
    rows.sort(key=lambda r: (r["repo"], r["date"], r["path"]))
    json.dump(rows, open(os.path.join(analyze.WORK, f"rows-{analyze.HALF}.json"), "w"))
    rules = {"main": lambda r: r["groups"] >= 2, "soft": lambda r: r["both"] >= 0.5}
    fine = (4, 5, 6, 7, 8, 10, 12, 15, 19, 24, 30, 40, 55, 80, 120, 10**9)
    lines = (0, 40, 70, 100, 150, 200, 300, 400, 600, 900, 1400, 10**9)
    coarse = analyze.stratum
    by = {"as measured": coarse,
          "finer by declarations": lambda r: (r["repo"], r["date"], sum(r["declared"] >= x for x in fine)),
          "by declarations and lines": lambda r: (r["repo"], r["date"], coarse(r)[2], sum(r["lines"] >= x for x in lines) // 2),
          "finer, repositories pooled": lambda r: (r["path"].endswith("py"), sum(r["declared"] >= x for x in fine), sum(r["lines"] >= x for x in lines))}
    for name, named in rules.items():
        for label, stratum in by.items():
            analyze.stratum = stratum
            print(f"{name:5} {label:28} {analyze.ratio(rows, named):.2f}  [{', '.join(f'{x:.2f}' for x in analyze.interval(rows, named))}]")
        analyze.stratum = by["as measured"]
        repos = {r["repo"] for r in rows if r["split"]}
        without = sorted((analyze.ratio([r for r in rows if r["repo"] != repo], named), repo) for repo in repos)
        print(f"{name:5} without one repository: from {without[0][0]:.2f} ({without[0][1]}) to {without[-1][0]:.2f} ({without[-1][1]})")
    top = collections.Counter(r["repo"] for r in rows if r["split"]).most_common(6)
    print("splits by repository", top)
