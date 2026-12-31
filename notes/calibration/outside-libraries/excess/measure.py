#!/usr/bin/env python3
"""Measures M1 to M4 before and after each pull request or commit.

Usage: measure.py SCRATCH CLIENT_GO_CLONE CLI_CLONE ../results.csv listA2.tsv listB2.tsv listC2.tsv listS.tsv
Writes results.csv and skipped.tsv next to this script, and one report for each row to SCRATCH/reports."""
import csv, json, os, shutil, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
SCRATCH = sys.argv[1]
CLONES = {"gitlab-org/api/client-go": sys.argv[2], "gitlab-org/cli": sys.argv[3]}
NO_LFS = "-c filter.lfs.process= -c filter.lfs.smudge= -c filter.lfs.required=false".split()
VALUES = "M1 M2 M3 M4 public modules libraries needed carried".split()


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
        archive = subprocess.Popen(["git", "-C", git_dir, *NO_LFS, "archive", sha], stdout=subprocess.PIPE)
        subprocess.run(["tar", "-x", "-C", tmp], stdin=archive.stdout, check=True)
        if archive.wait():
            raise RuntimeError(f"git archive {sha} failed")
        return json.loads(run(sys.executable, "-I", "-B", f"{HERE}/excess.py", tmp, "--packages"))
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


def commits(kind, repo, number):
    """The commits before and after a pull request, as ../measure.py finds them."""
    info = api(f"repos/{repo}/pulls/{number}")
    after = info["merge_commit_sha"]
    pages = json.loads(run("gh", "api", "--paginate", "--slurp", f"repos/{repo}/pulls/{number}/files?per_page=100"))
    files = [f["filename"] for page in pages for f in page if "vendor" not in f["filename"].split("/")]
    source = any(f.endswith(".go") for f in files)
    if kind == "A2" and not source and not any(os.path.basename(f) == "go.mod" for f in files):
        raise RuntimeError("no Go source file or go.mod changed")
    if kind == "B2" and not source:
        raise RuntimeError("no Go source file changed")
    commit = api(f"repos/{repo}/commits/{after}")
    parents = [p["sha"] for p in commit["parents"]]
    before = parents[0]
    if len(parents) == 1 and info["commits"] > 1:
        # A squash has the title of the pull request, a rebase that of its last commit.
        last = api(f"repos/{repo}/pulls/{number}/commits?per_page=100")[-1]["commit"]["message"].splitlines()[0]
        if commit["commit"]["message"].splitlines()[0] == last != info["title"]:
            for _ in range(info["commits"] - 1):
                before = api(f"repos/{repo}/commits/{before}")["parents"][0]["sha"]
    return before, after


def measure(row):
    kind, repo, number, before, after = row
    path = f"{SCRATCH}/reports/{kind}-{repo.replace('/', '_')}-{number}.json"
    if os.path.exists(path):
        with open(path) as file:
            return json.load(file)
    # Clones of the repositories of set S may lie in SCRATCH/S. Without them every commit is fetched.
    local = f"{SCRATCH}/S/{repo.replace('/', '_')}"
    clone, own = CLONES.get(repo) or (local if os.path.isdir(local) else None), None
    try:
        if not before:
            before, after = commits(kind, repo, number)
        if not clone:
            clone = own = tempfile.mkdtemp(prefix="git_", dir=SCRATCH)
            run("git", "init", "-q", clone)
            run("git", "-C", clone, "fetch", "-q", "--depth", "1", f"https://github.com/{repo}.git", before, after)
        b, a = scan(clone, before), scan(clone, after)
        if min(b["go_files"], a["go_files"]) < 20:
            raise RuntimeError("fewer than 20 Go files")
        result = [[kind, repo, number, before, after], b, a, None]
    except Exception as error:
        return [row, None, None, str(error)]
    finally:
        if own:
            shutil.rmtree(own, ignore_errors=True)
    with open(path, "w") as file:
        json.dump(result, file)
    return result


rows = [[r["set"], r["repository"], r["number"], r["before_sha"], r["after_sha"]] for r in csv.DictReader(open(sys.argv[4]))]
for path in sys.argv[5:]:
    for line in open(path):
        kind, repo, number, *rest = line.rstrip("\n").split("\t")
        # A commit of set S is listed with its parent, a pull request with its title.
        rows.append([kind, repo, number[:8], rest[0], number] if kind == "S" else [kind, repo, number, None, None])
os.makedirs(f"{SCRATCH}/reports", exist_ok=True)
with ThreadPoolExecutor(8) as pool:
    results = list(pool.map(measure, rows))
with open(f"{HERE}/skipped.tsv", "w") as skipped, open(f"{HERE}/results.csv", "w", newline="") as file:
    table = csv.writer(file, lineterminator="\n")
    table.writerow(["set", "repository", "number", "before_sha", "after_sha", *[f"{v}_{side}" for v in VALUES for side in ("before", "after")]])
    for row, b, a, error in results:
        if error:
            skipped.write("\t".join([*row[:3], error.replace("\n", " ")]) + "\n")
        else:
            table.writerow([*row, *["" if side[v] is None else side[v] for v in VALUES for side in (b, a)]])
