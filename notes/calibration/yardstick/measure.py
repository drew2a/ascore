#!/usr/bin/env python3
"""Scores the pull requests of the older runs again, before and after, with one build of ascore.

Usage: measure.py ASCORE SCRATCH
Appends to reports.jsonl next to this script and writes skipped.tsv; the edges go to
SCRATCH/edges. A pull request that is already in reports.jsonl is not measured again."""
import csv, gzip, json, os, shutil, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor, as_completed

HERE = os.path.dirname(os.path.abspath(__file__))
ASCORE, SCRATCH = sys.argv[1], sys.argv[2]
SOURCES = {
    "typescript": "pull-requests/results-score-version-4.csv",
    "python": "python/results.csv",
    "rust": "rust/results.csv",
    "go": "go/results.csv",
}
# A repository that is gone must fail instead of asking for a password.
os.environ["GIT_TERMINAL_PROMPT"] = "0"
# The user's git configuration may call git-lfs, which breaks the archive where it is not installed.
os.environ["GIT_CONFIG_GLOBAL"] = "/dev/null"


def run(*cmd):
    r = subprocess.run(cmd, capture_output=True, text=True)
    if r.returncode:
        raise RuntimeError(f"{cmd[0]} {cmd[-1]}: {r.stderr.strip()[:200]}")
    return r.stdout


def pull_requests():
    for language, path in SOURCES.items():
        for row in csv.DictReader(open(f"{HERE}/../{path}")):
            pull = {"language": language, "set": row["set"], "repository": row.get("repo") or row["repository"],
                    "number": int(row.get("pr") or row["number"])}
            if "changes_code" in row:
                pull["changes_code"] = int(row["changes_code"])
            yield pull, {"before": row["before_sha"], "after": row["after_sha"]}


def scan(git_dir, sha, edges_path):
    tree = tempfile.mkdtemp(prefix="cal_", dir=SCRATCH)
    try:
        archive = subprocess.Popen(["git", "-C", git_dir, "archive", sha], stdout=subprocess.PIPE)
        subprocess.run(["tar", "-x", "-C", tree], stdin=archive.stdout, check=True)
        if archive.wait():
            raise RuntimeError(f"git archive {sha} failed")
        report = json.loads(run(ASCORE, "--json", tree))
        with gzip.open(edges_path, "wt") as edges:
            edges.write(run(ASCORE, "--edges", tree))
        report.pop("offenders", None)
        return report
    finally:
        shutil.rmtree(tree, ignore_errors=True)


def edges_path(pull, side):
    return f"{SCRATCH}/edges/{pull['language']}@{pull['repository'].replace('/', '__')}@{pull['number']}@{side}.json.gz"


def measure(pull, commits):
    repo = pull["repository"]
    clone = tempfile.mkdtemp(prefix="git_", dir=SCRATCH)
    try:
        run("git", "init", "-q", clone)
        run("git", "-C", clone, "fetch", "-q", "--depth", "1", f"https://github.com/{repo}.git", *commits.values())
        return [{**pull, "side": side, "commit": sha, "report": scan(clone, sha, edges_path(pull, side))}
                for side, sha in commits.items()]
    finally:
        shutil.rmtree(clone, ignore_errors=True)


os.makedirs(f"{SCRATCH}/edges", exist_ok=True)
key = lambda line: (line["language"], line["repository"], line["number"])
with ThreadPoolExecutor(6) as pool, open(f"{HERE}/reports.jsonl", "a+") as reports, open(f"{HERE}/skipped.tsv", "w") as skipped:
    reports.seek(0)
    reported = {key(json.loads(line)) for line in reports}
    # The edges are kept outside git, so a fresh clone has the reports and must still fetch the trees.
    has_edges = lambda pull: all(os.path.exists(edges_path(pull, side)) for side in ("before", "after"))
    jobs = {pool.submit(measure, pull, commits): pull for pull, commits in pull_requests()
            if key(pull) not in reported or not has_edges(pull)}
    for job in as_completed(jobs):
        pull = jobs[job]
        try:
            # Both sides in one write, so an interrupted run leaves no half of a pull request.
            lines = job.result()
            if key(pull) not in reported:
                reports.write("".join(json.dumps(line) + "\n" for line in lines))
                reports.flush()
        except Exception as error:
            skipped.write("\t".join([pull["language"], pull["set"], pull["repository"], str(pull["number"]), " ".join(str(error).split())]) + "\n")
            skipped.flush()
