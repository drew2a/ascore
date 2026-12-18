#!/usr/bin/env python3
"""Scores merged pull requests before and after.

Usage: measure.py ASCORE SCRATCH LIST.tsv ...   (columns: set, repository, number, title)
Writes reports.jsonl, results.csv and skipped.tsv next to this script."""
import csv, json, os, shutil, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
ASCORE, SCRATCH = sys.argv[1], sys.argv[2]
METRICS = "acyclicity modularity coupling fan_out main_sequence".split()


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
        report = json.loads(run(ASCORE, "--json", tmp))
        # The report counts Go packages, and the rule of the protocol is about files.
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
        files = [f["filename"] for f in api(f"repos/{repo}/pulls/{number}/files?per_page=100")]
        go = [f for f in files if f.endswith(".go") and not f.endswith("_test.go")]
        if kind == "A" and len(go) * 2 < len([f for f in files if "." in f and not f.endswith((".md", ".mod", ".sum"))]):
            raise RuntimeError("most changed files are not Go sources")
        if kind == "A" and not go:
            raise RuntimeError("no Go source changed")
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
            sides = {"before": scan(clone, before), "after": scan(clone, after)}
        finally:
            shutil.rmtree(clone, ignore_errors=True)
        if min(s["go_files"] for s in sides.values()) < 20:
            raise RuntimeError("fewer than 20 Go files")
        return row, before, after, sides, None, bool(go)
    except Exception as error:
        return row, None, None, None, str(error), None


rows = [line.rstrip("\n").split("\t") for path in sys.argv[3:] for line in open(path)]
with ThreadPoolExecutor(6) as pool, open(f"{HERE}/reports.jsonl", "w") as reports, \
        open(f"{HERE}/skipped.tsv", "w") as skipped, open(f"{HERE}/results.csv", "w", newline="") as results:
    table = csv.writer(results, lineterminator="\n")
    table.writerow(["set", "repository", "number", "title", "before_sha", "after_sha", "changes_code", "files_before", "score_before", "score_after",
                    *[f"{m}_delta" for m in METRICS], "cycles_before", "cycles_after", "files_in_cycles_before", "files_in_cycles_after"])
    for row, before, after, sides, error, changes_code in pool.map(measure, rows):
        if error:
            skipped.write("\t".join([*row[:3], error.replace("\n", " ")]) + "\n")
            continue
        b, a = sides["before"], sides["after"]
        for side, report in sides.items():
            report.pop("offenders", None)
            reports.write(json.dumps({"set": row[0], "repository": row[1], "number": int(row[2]), "side": side, "report": report}) + "\n")
        delta = lambda m: None if None in (a["metrics"][m]["score"], b["metrics"][m]["score"]) else round(a["metrics"][m]["score"] - b["metrics"][m]["score"], 6)
        table.writerow([*row, before, after, int(changes_code), b["counts"]["files"], b["score"], a["score"], *map(delta, METRICS),
                        b["counts"]["cycles"], a["counts"]["cycles"], b["counts"]["files_in_cycles"], a["counts"]["files_in_cycles"]])
