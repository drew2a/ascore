#!/usr/bin/env python3
"""Measures the six candidates before and after each pull request or commit.

Usage: measure.py SCRATCH CLIENT_GO_CLONE CLI_CLONE STEP
STEP is one of
  old  reads ../excess/results.csv and writes results-old.csv
  gomod  finds the commits of listA3.tsv and writes gomod.tsv, the number of go.mod files on both sides
  new  reads the four new lists and gomod.tsv and writes results.csv and skipped.tsv
Files are written next to this script. SCRATCH keeps the clones, one report for each row in reports-exposure/, and
packages.jsonl with needed and carried of every package of every tree."""
import csv, json, os, shutil, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
SCRATCH, STEP = sys.argv[1], sys.argv[4]
CLONES = {"gitlab-org/api/client-go": sys.argv[2], "gitlab-org/cli": sys.argv[3]}
ASCORE = f"{HERE}/../../../../target/release/ascore"
NO_LFS = "-c filter.lfs.process= -c filter.lfs.smudge= -c filter.lfs.required=false".split()
VALUES = "R0 R25 R50 L0 L25 L50 packages modules libraries needed carried".split()


def run(*cmd):
    r = subprocess.run(cmd, capture_output=True, text=True)
    if r.returncode:
        raise RuntimeError(f"{cmd[0]} {cmd[-1]}: {r.stderr.strip()[:100]}")
    return r.stdout


def api(path):
    return json.loads(run("gh", "api", path))


def scan(git_dir, sha, coupling):
    tmp = tempfile.mkdtemp(prefix="cal_", dir=SCRATCH)
    try:
        archive = subprocess.Popen(["git", "-C", git_dir, *NO_LFS, "archive", sha], stdout=subprocess.PIPE)
        subprocess.run(["tar", "-x", "-C", tmp], stdin=archive.stdout, check=True)
        if archive.wait():
            raise RuntimeError(f"git archive {sha} failed")
        report = json.loads(run(sys.executable, "-I", "-B", f"{HERE}/exposure.py", tmp, "--packages"))
        if coupling:
            report["coupling"] = json.loads(run(ASCORE, "--json", tmp))["metrics"]["coupling"]["score"]
        return report
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


def commits(kind, repo, number):
    """The commits before and after a pull request, as ../excess/measure.py finds them."""
    info = api(f"repos/{repo}/pulls/{number}")
    after = info["merge_commit_sha"]
    pages = json.loads(run("gh", "api", "--paginate", "--slurp", f"repos/{repo}/pulls/{number}/files?per_page=100"))
    files = [f["filename"] for page in pages for f in page if "vendor" not in f["filename"].split("/")]
    source = any(f.endswith(".go") for f in files)
    if kind == "A3" and not source and not any(os.path.basename(f) == "go.mod" for f in files):
        raise RuntimeError("no Go source file or go.mod changed")
    if kind == "B3" and not source:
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
    if repo in CLONES:
        return CLONES[repo], before, after
    whole = f"{SCRATCH}/S/{repo.replace('/', '_')}"
    if os.path.isdir(whole):
        return whole, before, after
    clone = f"{SCRATCH}/git/{kind}-{repo.replace('/', '_')}-{number}"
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


def go_mods(clone, sha):
    """Counts the go.mod files that excess.py reads."""
    sys.path.insert(0, f"{HERE}/..")
    from footprint import skipped
    paths = [p.split("/") for p in run("git", "-C", clone, "ls-tree", "-r", "--name-only", "-z", sha).split("\0")]
    return sum(p[-1] == "go.mod" and not any(map(skipped, p[:-1])) for p in paths)


def measure(row):
    kind, repo, number, before, after = row
    path = f"{SCRATCH}/reports-exposure/{kind}-{repo.replace('/', '_')}-{number}.json"
    if os.path.exists(path):
        with open(path) as file:
            return json.load(file)
    try:
        clone, before, after = fetched(*row)
        b, a = scan(clone, before, False), scan(clone, after, kind in ("C3", "S2"))
        if min(b["go_files"], a["go_files"]) < 20:
            raise RuntimeError("fewer than 20 Go files")
        result = [[kind, repo, number, before, after], b, a, None]
    except Exception as error:
        return [row, None, None, str(error)]
    with open(path, "w") as file:
        json.dump(result, file)
    return result


def count_modules(row):
    try:
        clone, before, after = fetched(*row)
        return [*row[:3], before, after, go_mods(clone, before), go_mods(clone, after)]
    except Exception as error:
        return [*row[:3], "", "", "", str(error).replace("\n", " ")]


def listed(name):
    rows = []
    for line in open(f"{HERE}/{name}"):
        kind, repo, number, *rest = line.rstrip("\n").split("\t")
        # A commit of set S2 is listed with its parent, a pull request with its title.
        rows.append([kind, repo, number[:8], rest[0], number] if kind == "S2" else [kind, repo, number, None, None])
    return rows


for name in ("reports-exposure", "git"):
    os.makedirs(f"{SCRATCH}/{name}", exist_ok=True)
with ThreadPoolExecutor(8) as pool:
    if STEP == "gomod":
        with open(f"{HERE}/gomod.tsv", "w") as file:
            for row in pool.map(count_modules, listed("listA3.tsv")):
                file.write("\t".join(map(str, row)) + "\n")
        sys.exit()
    if STEP == "old":
        rows = [[r["set"], r["repository"], r["number"], r["before_sha"], r["after_sha"]]
                for r in csv.DictReader(open(f"{HERE}/../excess/results.csv"))]
        counts = {}
    else:
        rows = [row for name in ("listA3.tsv", "listB3.tsv", "listC3.tsv", "listS2.tsv") for row in listed(name)]
        counts = {tuple(r[1:3]): r[5:7] for r in (line.rstrip("\n").split("\t") for line in open(f"{HERE}/gomod.tsv"))}
    results = list(pool.map(measure, rows))
suffix = "-old" if STEP == "old" else ""
with open(f"{HERE}/skipped{suffix}.tsv", "w") as skips, open(f"{HERE}/results{suffix}.csv", "w", newline="") as file, \
        open(f"{SCRATCH}/packages{suffix}.jsonl", "w") as packages:
    table = csv.writer(file, lineterminator="\n")
    table.writerow(["set", "repository", "number", "before_sha", "after_sha", *[f"{v}_{side}" for v in VALUES for side in ("before", "after")],
                    "go_mod_before", "go_mod_after", "coupling_after"])
    for row, b, a, error in results:
        if error:
            skips.write("\t".join([*row[:3], error.replace("\n", " ")]) + "\n")
            continue
        table.writerow([*row, *["" if side[v] is None else side[v] for v in VALUES for side in (b, a)],
                        *(counts.get((row[1], row[2]), ["", ""]) if row[0] == "A3" else ["", ""]), a.get("coupling", "")])
        for side, sha in ((b, row[3]), (a, row[4])):
            packages.write(json.dumps({"repository": row[1], "commit": sha, "packages": {
                d: [p["needed"], p["carried"]] for d, p in side["per_package"].items()}}) + "\n")
