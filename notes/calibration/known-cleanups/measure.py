#!/usr/bin/env python3
"""Measure ascore (new and old) along the history of a restructuring.
usage: measure.py cases.json [case-id ...]"""
import json, subprocess, sys, os, tempfile, shutil, csv, datetime
ROOT = os.path.dirname(os.path.abspath(__file__))
NEW = ".claude/worktrees/agent-a6b2dcc8b46066be2/target/release/ascore"
OLD = "target/release/ascore"
COLS = "case,repo,scope,binary,role,commit,date,files,score,acyclicity,modularity,coupling,fan_out,depth,main_sequence,cycles,cycle_groups,files_in_cycles,god_files,directories".split(",")

def git(clone, *a):
    return subprocess.run(["git", "-C", clone, *a], capture_output=True, text=True, check=True).stdout.strip()

def month_commit(clone, branch, y, m):
    ny, nm = (y + (m == 12), 1 if m == 12 else m + 1)
    nxt = f"{ny}-{nm:02d}-01T00:00:00Z"
    sha = git(clone, "rev-list", "--first-parent", "-1", f"--before={nxt}", branch)
    if not sha: return None
    d = git(clone, "show", "-s", "--format=%cI", sha)
    dt = datetime.datetime.fromisoformat(d)
    if (dt.year, dt.month) != (y, m): return None  # no commit in that month
    return sha

def shift(y, m, k):
    t = y * 12 + (m - 1) + k
    return t // 12, t % 12 + 1

def run(binary, d):
    r = subprocess.run([binary, "--json", d], capture_output=True, text=True)
    try: return json.loads(r.stdout)
    except Exception: return None

def row(case, repo, scope, bname, role, sha, date, rep):
    c = rep.get("counts", {}); mt = rep.get("metrics", {})
    g = lambda k: (mt.get(k) or {}).get("score")
    return dict(case=case, repo=repo, scope=scope, binary=bname, role=role, commit=sha[:12], date=date,
        files=c.get("files"), score=rep.get("score"), acyclicity=g("acyclicity"), modularity=g("modularity"),
        coupling=g("coupling"), fan_out=g("fan_out"), depth=g("depth"), main_sequence=g("main_sequence"),
        cycles=c.get("cycles"), cycle_groups=c.get("cycle_groups"), files_in_cycles=c.get("files_in_cycles"),
        god_files=c.get("god_files"), directories=c.get("directories"))

def main():
    cfg = json.load(open(sys.argv[1])); only = sys.argv[2:]
    out = os.path.join(ROOT, "results"); os.makedirs(out, exist_ok=True)
    for cs in cfg:
        if only and cs["id"] not in only: continue
        clone = os.path.join(ROOT, "clones", cs["dir"]); br = cs.get("branch", "HEAD")
        roles = [("before", cs["before"]), ("after", cs["after"])]
        sy, sm = map(int, cs["start_date"][:7].split("-")); ey, em = map(int, cs["end_date"][:7].split("-"))
        for k in range(1, 7):
            y, m = shift(sy, sm, -k); s = month_commit(clone, br, y, m)
            if s: roles.append((f"month-{k}", s))
            y, m = shift(ey, em, k)
            if (y, m) <= tuple(map(int, datetime.date.today().isoformat()[:7].split("-")[:2])):
                s = month_commit(clone, br, y, m)
                if s: roles.append((f"month+{k}", s))
        rows = []
        for role, sha in roles:
            sha = git(clone, "rev-parse", sha)
            date = git(clone, "show", "-s", "--format=%cI", sha)[:10]
            for scope in cs["scopes"]:
                tmp = tempfile.mkdtemp(prefix="asc-", dir=os.path.join(ROOT, "tmp"))
                try:
                    # Extract the whole tree: tsconfig path aliases live at the repository root.
                    p = subprocess.run(f"git -C '{clone}' archive {sha} | tar -x -C '{tmp}'", shell=True, capture_output=True, text=True)
                    target = os.path.join(tmp, scope) if scope != "." else tmp
                    if not os.path.isdir(target):
                        print("missing scope", cs["id"], scope, role, p.stderr[:200], flush=True); continue
                    for bname, b in (("new", NEW), ("old", OLD)):
                        rep = run(b, target)
                        if rep: rows.append(row(cs["id"], cs["repo"], scope, bname, role, sha, date, rep))
                finally:
                    shutil.rmtree(tmp, ignore_errors=True)
            print(cs["id"], role, sha[:8], date, flush=True)
        with open(os.path.join(out, cs["id"] + ".csv"), "w", newline="") as f:
            w = csv.DictWriter(f, COLS); w.writeheader(); w.writerows(rows)
main()
