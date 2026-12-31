#!/usr/bin/env python3
"""Measures R, L and P before and after each pull request or commit.

Usage: measure.py SCRATCH OLD_SCRATCH CLIENT_GO_CLONE CLI_CLONE STEP
STEP is one of
  old  reads ../results.csv, ../excess/results.csv and ../exposure/results.csv and writes results-old.csv
  new  reads the four new lists and writes results.csv and skipped.tsv
Files are written next to this script. The column "changed" is the number of packages, in both trees, that need another
set. SCRATCH keeps the new clones, one report for each row in reports-isolation/, and
packages*.jsonl with the lines and the needed libraries of every package of every tree. OLD_SCRATCH is the scratch
directory of ../exposure/measure.py, whose clones are used for the old sets."""
import csv, json, os, shutil, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
SCRATCH, OLD, STEP = sys.argv[1], sys.argv[2], sys.argv[5]
CLONES = {"gitlab-org/api/client-go": sys.argv[3], "gitlab-org/cli": sys.argv[4]}
ASCORE = f"{HERE}/../../../../target/release/ascore"
NO_LFS = "-c filter.lfs.process= -c filter.lfs.smudge= -c filter.lfs.required=false".split()
VALUES = "R L P lines packages libraries needed_mean".split()


def run(*cmd):
    r = subprocess.run(cmd, capture_output=True, text=True)
    if r.returncode:
        raise RuntimeError(f"{cmd[0]} {cmd[-1]}: {r.stderr.strip()[:100]}")
    return r.stdout


def api(path):
    return json.loads(run("gh", "api", path))


def scan(git_dir, sha, metrics):
    tmp = tempfile.mkdtemp(prefix="cal_", dir=SCRATCH)
    try:
        archive = subprocess.Popen(["git", "-C", git_dir, *NO_LFS, "archive", sha], stdout=subprocess.PIPE)
        subprocess.run(["tar", "-x", "-C", tmp], stdin=archive.stdout, check=True)
        if archive.wait():
            raise RuntimeError(f"git archive {sha} failed")
        report = json.loads(run(sys.executable, "-I", "-B", f"{HERE}/isolation.py", tmp, "--packages"))
        if metrics:
            report["metrics"] = {k: m["score"] for k, m in json.loads(run(ASCORE, "--json", tmp))["metrics"].items()}
        return report
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


def commits(kind, repo, number):
    """The commits before and after a pull request, as ../exposure/measure.py finds them."""
    info = api(f"repos/{repo}/pulls/{number}")
    after = info["merge_commit_sha"]
    pages = json.loads(run("gh", "api", "--paginate", "--slurp", f"repos/{repo}/pulls/{number}/files?per_page=100"))
    files = [f["filename"] for page in pages for f in page if "vendor" not in f["filename"].split("/")]
    if kind in ("E", "B4") and not any(f.endswith(".go") for f in files):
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


def fetched(kind, repo, number, before, after):
    """The clone that holds both commits. It is kept, so that a case can be read again."""
    name = repo.replace("/", "_")
    if repo in CLONES:
        return CLONES[repo], before, after
    for whole in (f"{SCRATCH}/S/{name}", f"{OLD}/S/{name}"):
        if os.path.isdir(whole):
            return whole, before, after
    clone = f"{OLD}/git/{kind}-{name}-{number}"
    if not os.path.exists(f"{clone}.json"):
        clone = f"{SCRATCH}/git/{kind}-{name}-{number}"
    done = f"{clone}.json"
    if os.path.exists(done):
        with open(done) as file:
            return clone, *json.load(file)
    if not before:
        before, after = commits(kind, repo, number)
    shutil.rmtree(clone, ignore_errors=True)
    run("git", "init", "-q", clone)
    run("git", "-C", clone, "fetch", "-q", "--depth", "1", f"https://github.com/{repo}.git", before, after)
    with open(done, "w") as file:
        json.dump([before, after], file)
    return clone, before, after


def measure(row):
    kind, repo, number, before, after = row
    path = f"{SCRATCH}/reports-isolation/{kind}-{repo.replace('/', '_')}-{number}.json"
    if os.path.exists(path):
        with open(path) as file:
            return json.load(file)
    try:
        clone, before, after = fetched(*row)
        b, a = scan(clone, before, False), scan(clone, after, kind in ("C4", "S3"))
        if min(b["go_files"], a["go_files"]) < 20:
            raise RuntimeError("fewer than 20 Go files")
        result = [[kind, repo, number, before, after], b, a, None]
    except Exception as error:
        return [row, None, None, str(error)]
    with open(path, "w") as file:
        json.dump(result, file)
    return result


def listed(name):
    rows = []
    for line in open(f"{HERE}/{name}"):
        kind, repo, number, *rest = line.rstrip("\n").split("\t")
        # A commit of set S3 is listed with its parent, a pull request with its title.
        rows.append([kind, repo, number[:8], rest[0], number] if kind == "S3" else [kind, repo, number, None, None])
    return rows


for name in ("reports-isolation", "git"):
    os.makedirs(f"{SCRATCH}/{name}", exist_ok=True)
if STEP == "old":
    rows = {}
    for name in ("results.csv", "excess/results.csv", "exposure/results.csv"):
        for r in csv.DictReader(open(f"{HERE}/../{name}")):
            row = [r["set"], r["repository"], r["number"], r["before_sha"], r["after_sha"]]
            rows[tuple(row[:3])] = row
    rows = list(rows.values())
else:
    rows = [row for name in ("listE.tsv", "listB4.tsv", "listC4.tsv", "listS3.tsv") for row in listed(name)]
with ThreadPoolExecutor(8) as pool:
    results = list(pool.map(measure, rows))
suffix = "-old" if STEP == "old" else ""
metrics = [] if STEP == "old" else sorted({m for _, _, a, _ in results if a for m in a.get("metrics", {})})
with open(f"{HERE}/skipped{suffix}.tsv", "w") as skips, open(f"{HERE}/results{suffix}.csv", "w", newline="") as file, \
        open(f"{SCRATCH}/packages{suffix}.jsonl", "w") as packages:
    table = csv.writer(file, lineterminator="\n")
    table.writerow(["set", "repository", "number", "before_sha", "after_sha",
                    *[f"{v}_{side}" for v in VALUES for side in ("before", "after")], "changed", *[f"{m}_after" for m in metrics]])
    for row, b, a, error in results:
        if error:
            skips.write("\t".join([*row[:3], error.replace("\n", " ")]) + "\n")
            continue
        table.writerow([*row, *["" if side[v] is None else side[v] for v in VALUES for side in (b, a)],
                        sum(p["needed"] != a["per_package"][d]["needed"] for d, p in b["per_package"].items() if d in a["per_package"]),
                        *["" if a.get("metrics", {}).get(m) is None else a["metrics"][m] for m in metrics]])
        for side, sha in ((b, row[3]), (a, row[4])):
            packages.write(json.dumps({"repository": row[1], "commit": sha, "packages": {
                d: [p["lines"], p["needed"]] for d, p in side["per_package"].items()}}) + "\n")
