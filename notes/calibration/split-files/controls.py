"""How often the definition of a split fires on pull requests that split nothing,
and how many of the titles that claim a split it confirms.
Usage: controls.py <scratch folder>"""
import collections, glob, os, sys

from rule import Tree, load, splits

count = collections.defaultdict(lambda: [0, 0, 0, 0])
for new in sorted(glob.glob(os.path.join(sys.argv[1], "prs", "*@after.gz"))):
    kind = os.path.basename(new)[0]
    a, b = Tree(load(new.replace("@after", "@before"))), Tree(load(new))
    found = splits(a, b)
    eligible = {f["path"] for f in a.files()}
    c = count[kind]
    c[0] += 1
    c[1] += bool(found)
    c[2] += len(found)
    c[3] += len(found.keys() & eligible)
for kind, (n, some, files, eligible) in sorted(count.items()):
    print({"S": "titles that say split", "C": "documentation and tests"}[kind], f"measured {n}, with a split {some}, files split {files}, eligible {eligible}")
