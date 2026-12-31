#!/usr/bin/env python3
"""Measures the footprint before and after each pull request of sets A, B and C and each commit of set D.

Usage: measure.py SCRATCH CLIENT_GO_CLONE CLI_CLONE LIST.tsv ...   (columns: set, repository, number, title)
Writes results.csv and skipped.tsv next to this script, and reports.jsonl with the libraries of every module to SCRATCH."""
import csv, json, os, shutil, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
SCRATCH = sys.argv[1]
CLONES = {"gitlab-org/api/client-go": sys.argv[2], "gitlab-org/cli": sys.argv[3]}
VALUES = "footprint modules libraries files".split()


def run(*cmd):
    r = subprocess.run(cmd, capture_output=True, text=True)
    if r.returncode:
        raise RuntimeError(f"{cmd[0]} {cmd[-1]}: {r.stderr.strip()[:100]}")
    return r.stdout


def api(path):
    return json.loads(run("gh", "api", path))


def scan(git_dir, sha):
    tmp = tempfile.mkdtemp(prefix="cal_", dir=SCRATCH)
    try:
        archive = subprocess.Popen(["git", "-C", git_dir, "archive", sha], stdout=subprocess.PIPE)
        subprocess.run(["tar", "-x", "-C", tmp], stdin=archive.stdout, check=True)
        if archive.wait():
            raise RuntimeError(f"git archive {sha} failed")
        report = json.loads(run(sys.executable, "-I", f"{HERE}/footprint.py", tmp))
        skipped = lambda name: name in ("vendor", "testdata") or name.startswith(("_", "."))
        report["go_files"] = 0
        for top, dirs, names in os.walk(tmp):
            dirs[:] = [name for name in dirs if not skipped(name)]
            report["go_files"] += sum(n.endswith(".go") and not n.endswith("_test.go") and not skipped(n) for n in names)
        return report
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


def measure(row):
    kind, repo, number, title = row
    try:
        info = api(f"repos/{repo}/pulls/{number}")
        after = info["merge_commit_sha"]
        pages = json.loads(run("gh", "api", "--paginate", "--slurp", f"repos/{repo}/pulls/{number}/files?per_page=100"))
        files = [f["filename"] for page in pages for f in page if "vendor" not in f["filename"].split("/")]
        source = any(f.endswith(".go") for f in files)
        go_mod = any(os.path.basename(f) == "go.mod" for f in files)
        if kind in "AB" and not source and not go_mod:
            raise RuntimeError("no Go source file or go.mod changed")
        if kind == "B" and not source:
            raise RuntimeError("only go.mod changed")
        commit = api(f"repos/{repo}/commits/{after}")
        parents = [p["sha"] for p in commit["parents"]]
        before = parents[0]
        if len(parents) == 1 and info["commits"] > 1:
            # A squash has the title of the pull request, a rebase that of its last commit.
            last = api(f"repos/{repo}/pulls/{number}/commits?per_page=100")[-1]["commit"]["message"].splitlines()[0]
            if commit["commit"]["message"].splitlines()[0] == last != info["title"]:
                for _ in range(info["commits"] - 1):
                    before = api(f"repos/{repo}/commits/{before}")["parents"][0]["sha"]
        clone = tempfile.mkdtemp(prefix="git_", dir=SCRATCH)
        try:
            run("git", "init", "-q", clone)
            run("git", "-C", clone, "fetch", "-q", "--depth", "1", f"https://github.com/{repo}.git", before, after)
            return check(row, before, after, clone)
        finally:
            shutil.rmtree(clone, ignore_errors=True)
    except Exception as error:
        return row, None, None, None, None, str(error)


def measure_commit(row):
    clone = CLONES[row[1]]
    try:
        before, after = run("git", "-C", clone, "rev-parse", f"{row[2]}^1", row[2]).split()
        return check(row, before, after, clone)
    except Exception as error:
        return row, None, None, None, None, str(error)


def check(row, before, after, clone):
    b, a = scan(clone, before), scan(clone, after)
    if min(b["go_files"], a["go_files"]) < 20:
        raise RuntimeError("fewer than 20 Go files")
    if None in (b["footprint"], a["footprint"]):
        raise RuntimeError("no Go file belongs to a module before or after, so there is no footprint")
    return row, before, after, b, a, None


rows = [line.rstrip("\n").split("\t") for path in sys.argv[4:] for line in open(path)]
commits = [["D", repo, sha[:8], ""] for repo, clone in CLONES.items()
           for sha in run("git", "-C", clone, "log", "--no-merges", "--author=Redko", "--format=%H").split()]
with ThreadPoolExecutor(6) as pool, open(f"{HERE}/skipped.tsv", "w") as skipped, \
        open(f"{HERE}/results.csv", "w", newline="") as results, open(f"{SCRATCH}/reports.jsonl", "w") as reports:
    table = csv.writer(results, lineterminator="\n")
    table.writerow(["set", "repository", "number", "before_sha", "after_sha", *[f"{v}_{side}" for v in VALUES for side in ("before", "after")]])
    for row, before, after, b, a, error in [*pool.map(measure, rows), *pool.map(measure_commit, commits)]:
        if error:
            skipped.write("\t".join([*row[:3], error.replace("\n", " ")]) + "\n")
            continue
        reports.write(json.dumps({"row": row, "before": b, "after": a}) + "\n")
        table.writerow([*row[:3], before, after, *[side[v] for v in VALUES for side in (b, a)]])
