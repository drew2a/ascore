"""Every split that the definition in rule.py found, with where each name went.
Usage: examples.py <scratch folder> > splits.jsonl"""
import collections, glob, json, multiprocessing, os, sys

from rule import Tree, load, splits

WORK = sys.argv[1]


def read(job):
    about, old, new = job
    a, b = Tree(load(old)), Tree(load(new))
    eligible = {f["path"] for f in a.files()}
    out = []
    for path, where in sorted(splits(a, b).items()):
        to = collections.defaultdict(list)
        for name, target in sorted(where.items()):
            to[target].append(name)
        out.append({**about, "path": path, "lines": a.facts[path]["lines"], "eligible": path in eligible, "to": to})
    return out


def jobs():
    trees = collections.defaultdict(list)
    for path in sorted(glob.glob(os.path.join(WORK, "year", "*.gz"))):
        repo, date = os.path.basename(path)[:-3].split("@")
        trees[repo.replace("__", "/")].append((date, path))
    for repo, dates in sorted(trees.items()):
        for (d, old), (e, new) in zip(dates, dates[1:]):
            if int(e[:4]) - int(d[:4]) == 1:
                yield {"repo": repo, "from": d, "to_date": e}, old, new
    for new in sorted(glob.glob(os.path.join(WORK, "prs", "S@*@after.gz"))):
        _, repo, number, _ = os.path.basename(new).split("@")
        yield {"repo": repo.replace("__", "/"), "pr": int(number)}, new.replace("@after", "@before"), new


if __name__ == "__main__":
    with multiprocessing.get_context("fork").Pool(6) as pool:
        for rows in pool.imap(read, list(jobs()), chunksize=4):
            for row in rows:
                print(json.dumps(row, ensure_ascii=False))
