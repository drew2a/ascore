#!/usr/bin/env python3
"""Dump the full ascore report (old and new binary) for every tree of both calibration sets."""
import csv, json, os, subprocess, tempfile, shutil, sys
S = "scratch"
BIN = {"v3": "target/release/ascore", "v4": S + "/bin/ascore-v4"}
N = "notes/calibration"
out = open(S + "/calib/reports.jsonl", "a")
done = set()
if os.path.exists(S + "/calib/reports.jsonl"):
    for l in open(S + "/calib/reports.jsonl"):
        r = json.loads(l); done.add((r["set"], r["case"], r["side"]))
def scan(clone, sha, meta):
    if (meta["set"], meta["case"], meta["side"]) in done: return
    tmp = tempfile.mkdtemp(prefix="cal_", dir=S + "/calib")
    try:
        p = subprocess.run(f"git -C '{clone}' archive {sha} | tar -x -C '{tmp}'", shell=True, capture_output=True, text=True)
        rec = dict(meta, sha=sha)
        for name, b in BIN.items():
            r = subprocess.run([b, "--json", tmp], capture_output=True, text=True)
            rep = json.loads(r.stdout); rep.pop("offenders", None); rec[name] = rep
        out.write(json.dumps(rec) + "\n"); out.flush(); print("ok", meta, flush=True)
    except Exception as e:
        print("FAIL", meta, e, flush=True)
    finally:
        shutil.rmtree(tmp, ignore_errors=True)
for cs in json.load(open(N + "/known-cleanups/cases.json")):
    for side in ("before", "after"):
        scan(f"{S}/known-cleanups/clones/{cs['dir']}", cs[side], {"set": "K", "case": cs["id"], "side": side})
for r in csv.DictReader(open(N + "/pull-requests/results-score-version-4.csv")):
    clone = f"{S}/groundtruth/clones/{r['repo'].replace('/', '__')}"
    for side in ("before", "after"):
        scan(clone, r[side + "_sha"], {"set": r["set"], "case": f"{r['repo']}#{r['pr']}", "side": side})
