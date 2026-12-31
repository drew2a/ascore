"""Find papers that a keyword search missed, by walking the citation graph.

Each line of seeds.txt is the title of a paper we already have. The script
finds each in OpenAlex, collects what it cites and what cites it, and ranks
every other work by the number of seeds that lead to it. A work that many of
our sources point at is likely to belong to the same field.

    python3 discover.py MIN_PATHS HOW_MANY > ranked.txt 2> seeds-matched.txt

Run it from this folder. seeds-matched.txt shows which OpenAlex record each
title was matched to: read it, because a title can match the wrong paper.
"""
import json, subprocess, urllib.parse, sys, time
from collections import defaultdict
OA = "https://api.openalex.org"
def get(url):
    for _ in range(3):
        out = subprocess.run(["curl", "-sS", "-m", "60", url], capture_output=True, text=True)
        try:
            return json.loads(out.stdout)
        except Exception:
            time.sleep(2)
    return {}
seeds = [l.strip() for l in open("seeds.txt") if l.strip()]
found = {}
for t in seeds:
    r = get(f"{OA}/works?search={urllib.parse.quote(t)}&per-page=1&select=id,title,publication_year,cited_by_count,referenced_works")
    res = r.get("results") or []
    if not res:
        print("NOT FOUND:", t, file=sys.stderr); continue
    w = res[0]; found[w["id"]] = w
    print(f"SEED {w['publication_year']} cites={w['cited_by_count']:5d} | {t[:50]} => {w['title'][:70]}", file=sys.stderr)
paths = defaultdict(set)
for sid, w in found.items():
    for ref in w.get("referenced_works", []):
        paths[ref].add(("ref", sid))
    cursor = "*"; pages = 0
    while cursor and pages < 3:
        r = get(f"{OA}/works?filter=cites:{sid.rsplit('/',1)[1]}&per-page=200&select=id&sort=cited_by_count:desc&cursor={cursor}")
        for x in r.get("results", []):
            paths[x["id"]].add(("cit", sid))
        cursor = (r.get("meta") or {}).get("next_cursor"); pages += 1
cand = [(len(v), k) for k, v in paths.items() if k not in found and len(v) >= int(sys.argv[1])]
cand.sort(reverse=True)
cand = cand[:int(sys.argv[2])]
ids = [k.rsplit("/",1)[1] for _, k in cand]
meta = {}
for i in range(0, len(ids), 50):
    r = get(f"{OA}/works?filter=openalex:{'|'.join(ids[i:i+50])}&per-page=50&select=id,title,publication_year,cited_by_count,type,doi,primary_location")
    for x in r.get("results", []):
        meta[x["id"]] = x
for n, k in cand:
    m = meta.get(k, {})
    src = ((m.get("primary_location") or {}).get("source") or {}).get("display_name") or ""
    refs = sum(1 for a,_ in paths[k] if a=="ref"); cits = n - refs
    print(f"{n:3d} (cited by {refs} seeds, cites {cits}) | {m.get('publication_year')} | {m.get('type')} | {m.get('cited_by_count')} | {(m.get('title') or '')[:110]} | {src[:40]} | {m.get('doi')}")
