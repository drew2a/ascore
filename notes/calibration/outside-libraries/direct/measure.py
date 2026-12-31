#!/usr/bin/env python3
"""Measures RK, RF, PK and PF before and after each pull request or commit.

Usage: measure.py SCRATCH OLD_SCRATCH... STEP
STEP is one of
  stage1  reads ../isolation/results.csv and the named cases of ../isolation/results-old.csv, writes results-stage1.csv
  stage2  reads the four new lists, writes results.csv and skipped.tsv
SCRATCH keeps the new clones and one report for each row in reports-direct/, with the files and the libraries of every package.
OLD_SCRATCH are the scratch directories of the earlier runs, whose clones are used for stage 1. The clones of
gitlab.com are looked for in OLD_SCRATCH/D/client-go."""
import csv, json, os, shutil, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
SCRATCH, OLD, STEP = sys.argv[1], sys.argv[2:-1], sys.argv[-1]
ASCORE = f"{HERE}/../../../../target/release/ascore"
NO_LFS = "-c filter.lfs.process= -c filter.lfs.smudge= -c filter.lfs.required=false".split()
VALUES = "RK RF PK PF packages files libraries d_mean".split()
NAMED = {("danmestas/EdgeSync", "23"), ("iden3/go-rapidsnark", "15"), ("datachainlab/cross", "39"), ("evilmartians/lefthook", "813"),
         ("confluentinc/confluent-kafka-go", "d98c1432"), ("gitlab-org/api/client-go", "a0dfb23a")}
csv.field_size_limit(10 ** 9)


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
        report = json.loads(run(sys.executable, "-I", "-B", f"{HERE}/direct.py", tmp, "--packages"))
        if metrics:
            report["metrics"] = {k: m["score"] for k, m in json.loads(run(ASCORE, "--json", tmp))["metrics"].items()}
        return report
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


def commits(kind, repo, number):
    """The commits before and after a pull request, as ../isolation/measure.py finds them."""
    info = api(f"repos/{repo}/pulls/{number}")
    after = info["merge_commit_sha"]
    pages = json.loads(run("gh", "api", "--paginate", "--slurp", f"repos/{repo}/pulls/{number}/files?per_page=100"))
    files = [f["filename"] for page in pages for f in page if "vendor" not in f["filename"].split("/")]
    if kind in ("E2", "B5") and not any(f.endswith(".go") for f in files):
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
    for scratch in (SCRATCH, *OLD):
        for clone in (f"{scratch}/S/{name}", f"{scratch}/git/{kind}-{name}-{number}", f"{scratch}/D/{repo.split('/')[-1]}"):
            if os.path.isdir(clone) and not subprocess.run(["git", "-C", clone, "cat-file", "-e", after], capture_output=True).returncode:
                return clone
    clone = f"{SCRATCH}/git/{kind}-{name}-{number}"
    shutil.rmtree(clone, ignore_errors=True)
    run("git", "init", "-q", clone)
    run("git", "-C", clone, "fetch", "-q", "--depth", "1", f"https://github.com/{repo}.git", before, after)
    return clone


def measure(row):
    kind, repo, number, before, after = row
    path = f"{SCRATCH}/reports-direct/{kind}-{repo.replace('/', '_')}-{number}.json"
    os.makedirs(os.path.dirname(path), exist_ok=True)
    if os.path.exists(path):
        with open(path) as file:
            return json.load(file)
    try:
        if not before:
            before, after = commits(kind, repo, number)
        clone = fetched(kind, repo, number, before, after)
        b, a = scan(clone, before, False), scan(clone, after, kind in ("C5", "S4"))
        if min(b["go_files"], a["go_files"]) < 20:
            raise RuntimeError("fewer than 20 Go files")
        result = [[kind, repo, number, before, after], b, a, None]
    except Exception as error:
        return [row, None, None, str(error)]
    with open(path, "w") as file:
        json.dump(result, file)
    return result


def listed(name):
    """A commit of S4 is listed with its parent, a pull request with its title and, once known, its two commits."""
    for line in open(f"{HERE}/{name}"):
        kind, repo, number, *rest = line.rstrip("\n").split("\t")
        yield [kind, repo, number[:8], rest[0], number] if kind == "S4" else [kind, repo, number, *(rest[1:3] or (None, None))]


if __name__ == "__main__":
    if STEP == "stage1":
        rows = [[r["set"], r["repository"], r["number"], r["before_sha"], r["after_sha"]]
                for name in ("results.csv", "results-old.csv") for r in csv.DictReader(open(f"{HERE}/../isolation/{name}"))
                if name == "results.csv" or (r["repository"], r["number"]) in NAMED]
    else:
        rows = [row for name in ("listE2.tsv", "listB5.tsv", "listC5.tsv", "listS4.tsv") for row in listed(name)]
    with ThreadPoolExecutor(8) as pool:
        results = list(pool.map(measure, rows))
    metrics = sorted({m for _, _, a, _ in results if a for m in a.get("metrics", {})})
    skips = []
    with open(f"{HERE}/results{'-stage1' if STEP == 'stage1' else ''}.csv", "w", newline="") as file:
        table = csv.writer(file, lineterminator="\n")
        table.writerow(["set", "repository", "number", "before_sha", "after_sha",
                        *[f"{v}_{side}" for v in VALUES for side in ("before", "after")], "d_changed", "come_or_go",
                        *[f"{m}_after" for m in metrics]])
        for row, b, a, error in results:
            if error:
                skips.append("\t".join([*row[:3], error.replace("\n", " ")]) + "\n")
                continue
            p, q = b["per_package"], a["per_package"]
            table.writerow([*row, *["" if side[v] is None else side[v] for v in VALUES for side in (b, a)],
                            sum(len(p[d]["imports"]) != len(q[d]["imports"]) for d in p.keys() & q.keys()), len(p.keys() ^ q.keys()),
                            *["" if a.get("metrics", {}).get(m) is None else a["metrics"][m] for m in metrics]])
    if STEP == "stage2":
        with open(f"{HERE}/skipped.tsv", "w") as file:
            file.writelines(skips)
    else:
        print(*skips, sep="", end="")
