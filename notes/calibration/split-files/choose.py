"""From what search.py found to the list of pull requests, by title alone.
Usage: choose.py <found.json> <list.tsv>"""
import hashlib, json, re, sys

FILE = r"(files?|modules?|monolith\w*|god[- ](file|module|object)s?|\S+\.(tsx?|jsx?|mjs|py)|utils?|helpers?|constants|types)"
SAYS = re.compile(
    rf"\b(split(ting|s)?|break(ing|s)?|broke)\b(?!.*\b(test|tests|spec|specs|docs?|css|scss|story|stories|workflow|ci|json|locale|bundle|chunk)\b)"
    rf".*\b{FILE}", re.I)
PARTS = re.compile(r"\b(into|up|apart|out|by)\b", re.I)
NOT = re.compile(r"\b(string|text|line|payment|bill|screen|pane|view|panel|button|code[- ]split|lazy|webpack|dataset|batch|split\(\)|revert|infinitive)\b", re.I)

rows = []
for n in json.load(open(sys.argv[1])):
    repo, title = n["repository"], n["title"]
    language = (repo["primaryLanguage"] or {}).get("name")
    if repo["isFork"] or repo["stargazerCount"] < 300 or repo["diskUsage"] > 200_000:
        continue
    if language not in ("TypeScript", "JavaScript", "Python") or not 3 <= n["changedFiles"] <= 150:
        continue
    if SAYS.search(title) and PARTS.search(title) and not NOT.search(title):
        rows.append((repo["nameWithOwner"], n["number"], title.replace("\t", " "), repo["stargazerCount"], n["mergeCommit"]["oid"], language))
# One per repository and 110 per language family, drawn by hash.
rows.sort(key=lambda r: hashlib.sha256(f"{r[0]}#{r[1]}".encode()).hexdigest())
kept, seen, per = [], set(), {"Python": 0, "TypeScript": 0}
for r in rows:
    family = "Python" if r[5] == "Python" else "TypeScript"
    if r[0] not in seen and per[family] < 110:
        seen.add(r[0])
        per[family] += 1
        kept.append(r)
with open(sys.argv[2], "w") as f:
    for repo, number, title, stars, sha, _ in kept:
        print("S", repo, number, title, stars, sha, sep="\t", file=f)
print(len(rows), "match,", len(kept), "kept,", per, "by family,",
      {l: sum(r[5] == l for r in kept) for l in ("TypeScript", "JavaScript", "Python")})
