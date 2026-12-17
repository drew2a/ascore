"""Does the rule point at the files that were split?
Usage: analyze.py <scratch folder> <year or prs> <half: 0, 1 or all> [variant ...]
Half 0 is for tuning. Half 1 is measured once."""
import collections, glob, hashlib, math, multiprocessing, os, random, statistics, sys

from rule import Tree, load, rand_index, splits

WORK, SOURCE, HALF = sys.argv[1:4]
VARIANTS = {
    "main": {},
    "tests import too": {"tests": True},
    "importers only": {"inside": False},
    "loose code joins nothing": {"through_code": False},
    "constants join nothing": {"drop_kinds": ("const",)},
    "constants and types join nothing": {"drop_kinds": ("const", "type")},
    "importers of over half join nothing": {"hub": 0.5},
    "importers of over a third join nothing": {"hub": 0.34},
    "over half, constants and types": {"hub": 0.5, "drop_kinds": ("const", "type"), "through_code": False},
    "over a third, constants and types": {"hub": 0.34, "drop_kinds": ("const", "type"), "through_code": False},
}
BINS = (4, 6, 10, 20, 40, 10**9)


def half(repo):
    return int(hashlib.sha256(repo.lower().encode()).hexdigest(), 16) % 2


def window(job):
    repo, date, old, new = job
    a, b = Tree(load(old)), Tree(load(new))
    truth = splits(a, b)
    rows = []
    for variant, options in VARIANTS.items():
        for f in a.files(**options):
            size = len(a.declared[f["path"]])
            if size < 4:
                continue  # the truth asks for two parts of two names
            groups = f["groups"]
            real = truth.get(f["path"])
            second = groups[1] if len(groups) > 1 else {"lines": 0, "importers": 0, "names": []}
            rows.append({
                "variant": variant, "repo": repo, "date": date, "path": f["path"],
                "python": f["path"].endswith((".py", ".pyi")),
                "declared": size, "lines": f["lines"], "importers": f["importers"], "hidden": f["hidden"],
                "groups": len(groups), "second_lines": second["lines"], "second_names": len(second["names"]),
                "second_importers": max((g["importers"] for g in groups[1:]), default=0),
                "strong": sum(g["importers"] >= 2 for g in groups),
                "split": real is not None,
                "rand": rand_index(real, f["group_of"]) if real else None,
            })
    return rows


def jobs():
    if SOURCE == "prs":
        for new in sorted(glob.glob(os.path.join(WORK, "prs", "S@*@after.gz"))):
            _, repo, number, _ = os.path.basename(new).split("@")
            repo = repo.replace("__", "/")
            if HALF == "all" or half(repo) == int(HALF):
                yield repo, number, new.replace("@after", "@before"), new
        return
    trees = collections.defaultdict(list)
    for path in sorted(glob.glob(os.path.join(WORK, "year", "*.gz"))):
        repo, date = os.path.basename(path)[:-3].split("@")
        repo = repo.replace("__", "/")
        if HALF == "all" or half(repo) == int(HALF):
            trees[repo].append((date, path))
    for repo, dates in sorted(trees.items()):
        for (d, old), (e, new) in zip(dates, dates[1:]):
            if int(e[:4]) - int(d[:4]) == 1:
                yield repo, d, old, new


def stratum(r):
    return r["repo"], r["date"], next(i for i, top in enumerate(BINS[1:]) if r["declared"] < top)


def ratio(rows, named):
    """Mantel-Haenszel risk ratio: named against not named, in one repository,
    one year and one class of size."""
    tables = collections.defaultdict(lambda: [0, 0, 0, 0])
    for r in rows:
        t = tables[stratum(r)]
        t[0 if named(r) else 2] += r["split"]
        t[1 if named(r) else 3] += 1
    up = sum(a * m / (n + m) for a, n, c, m in tables.values())
    down = sum(c * n / (n + m) for a, n, c, m in tables.values())
    return up / down if down else math.nan


def interval(rows, named, times=400):
    by_repo = collections.defaultdict(list)
    for r in rows:
        by_repo[r["repo"]].append(r)
    repos, rng, found = sorted(by_repo), random.Random(1), []
    parts = {}
    for repo in repos:  # the sums of one repository do not change
        tables = collections.defaultdict(lambda: [0, 0, 0, 0])
        for r in by_repo[repo]:
            t = tables[stratum(r)]
            t[0 if named(r) else 2] += r["split"]
            t[1 if named(r) else 3] += 1
        parts[repo] = (sum(a * m / (n + m) for a, n, c, m in tables.values()),
                       sum(c * n / (n + m) for a, n, c, m in tables.values()))
    for _ in range(times):
        sample = rng.choices(repos, k=len(repos))
        down = sum(parts[r][1] for r in sample)
        found.append(sum(parts[r][0] for r in sample) / down if down else math.inf)
    found.sort()
    return found[int(times * 0.025)], found[int(times * 0.975)]


def area(rows, score):
    """How often a split file outranks another file of the same tree (0.5 is chance)."""
    trees = collections.defaultdict(lambda: ([], []))
    for r in rows:
        trees[r["repo"], r["date"]][r["split"]].append(score(r))
    won = pairs = 0
    for no, yes in trees.values():
        for y in yes:
            won += sum((y > n) + (y == n) / 2 for n in no)
            pairs += len(no)
    return won / pairs if pairs else math.nan


NAMED = {
    "two groups": lambda r: r["groups"] >= 2,
    "two groups of two importers": lambda r: r["strong"] >= 2,
    "second group of 30 lines": lambda r: r["second_lines"] >= 30,
    "second group of a fifth of the lines": lambda r: r["second_lines"] * 5 >= r["lines"],
    "second group of 3 names": lambda r: r["second_names"] >= 3,
    "two importers and 30 lines": lambda r: r["strong"] >= 2 and r["second_lines"] >= 30,
}


def line(label, rows, named):
    hit = [r for r in rows if named(r)]
    split = sum(r["split"] for r in rows)
    low, high = interval(rows, named)
    rand = [r["rand"] for r in hit if r["split"] and r["rand"] is not None]
    print(f"{label:44} named {len(hit):6} ({len(hit) / len(rows):5.1%})  found {sum(r['split'] for r in hit):4} of {split} "
          f"({sum(r['split'] for r in hit) / max(split, 1):5.1%})  ratio {ratio(rows, named):5.2f} [{low:.2f}, {high:.2f}]  "
          f"cut {statistics.median(rand) if rand else math.nan:5.2f} (n={len(rand)})")


if __name__ == "__main__":
    only = sys.argv[4:]
    with multiprocessing.get_context("fork").Pool(6) as pool:
        rows = [r for part in pool.imap_unordered(window, list(jobs()), chunksize=4) for r in part]
    rows.sort(key=lambda r: (r["repo"], r["date"], r["path"]))
    main = [r for r in rows if r["variant"] == "main"]
    print(f"repositories {len({r['repo'] for r in main})}, pairs {len({(r['repo'], r['date']) for r in main})}, "
          f"eligible files {len(main)}, split {sum(r['split'] for r in main)}")
    print("\nThe main rule")
    line("all", main, NAMED["two groups"])
    line("TypeScript, JavaScript", [r for r in main if not r["python"]], NAMED["two groups"])
    line("Python", [r for r in main if r["python"]], NAMED["two groups"])
    print("\nArea under the curve, inside one tree")
    for label, score in (("declarations", lambda r: r["declared"]), ("lines", lambda r: r["lines"]),
                         ("importers", lambda r: r["importers"]), ("groups", lambda r: r["groups"]),
                         ("lines of the second group", lambda r: r["second_lines"])):
        print(f"  {label:28} {area(main, score):.3f}")
    for variant in VARIANTS:
        if only and variant not in only:
            continue
        print(f"\n{variant}")
        for label, named in NAMED.items():
            line("  " + label, [r for r in rows if r["variant"] == variant], named)
