"""Score the calibration commits with three depth rules and write depth.csv."""
import csv, json, os, shutil, subprocess, sys, tempfile
S = "scratch/"
B = S + "exp/target/release/ascore"
jobs = []  # (set, id, role, clone, sha)
for q in csv.DictReader(open(S + "groundtruth4/results.csv")):
    clone = S + "groundtruth/clones/" + q["repo"].replace("/", "__")
    for role in ("before", "after"):
        jobs.append((q["set"], q["repo"] + "#" + q["pr"], role, clone, q[role + "_sha"]))
seen = set()
for q in csv.DictReader(open(S + "known-cleanups/results.csv")):
    if q["scope"] == "." and q["binary"] == "new" and q["role"] in ("before", "after"):
        k = (q["case"], q["role"])
        if k in seen: continue
        seen.add(k)
        jobs.append(("K", q["case"], q["role"], S + "known-cleanups/clones/" + q["repo"].split("/")[1], q["commit"]))
w = csv.writer(open(S + "depthexp/depth.csv", "w", newline=""))
w.writerow(["set", "id", "role", "variant", "score", "depth", "max_depth", "files_in_cycles", "files"])
for s, i, role, clone, sha in jobs:
    d = tempfile.mkdtemp(prefix="dx-")
    try:
        a = subprocess.Popen(["git", "archive", sha], cwd=clone, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
        subprocess.run(["tar", "-x", "-C", d], stdin=a.stdout, check=True); a.wait()
        for v in ("one", "log", "size"):
            r = json.loads(subprocess.run([B, "--json", d], capture_output=True, text=True, env={**os.environ, "ASCORE_DEPTH": v}).stdout)
            w.writerow([s, i, role, v, r["score"], r["metrics"]["depth"]["score"], r["counts"]["max_depth"], r["counts"]["files_in_cycles"], r["counts"]["files"]])
    except Exception as e:
        print("fail", i, role, e, file=sys.stderr)
    finally:
        shutil.rmtree(d, ignore_errors=True)
