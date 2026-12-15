#!/usr/bin/env python3
"""Measure ascore before/after for merged PRs.
Usage: measure.py list.tsv   (columns: set, repo, pr, title; tab separated)
Writes results.csv and skipped.tsv next to this script."""
import csv, json, os, shutil, subprocess, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
ASCORE = "target/release/ascore"
COLS = ("set,repo,pr,title,before_sha,after_sha,files_before,files_after,score_before,score_after,"
        "score_delta,acyclicity_delta,cycles_before,cycles_after,files_in_cycles_before,"
        "files_in_cycles_after,modularity_delta,coupling_delta").split(",")


def run(cmd, **kw):
    return subprocess.run(cmd, capture_output=True, text=True, **kw)


def gh(path):
    r = run(["gh", "api", path])
    if r.returncode:
        raise RuntimeError("gh api failed: " + path)
    return json.loads(r.stdout)


def clone(repo):
    d = os.path.join(HERE, "clones", repo.replace("/", "__"))
    if not os.path.isdir(d):
        r = run(["git", "clone", "--quiet", "--filter=blob:none", "--no-checkout",
                 f"https://github.com/{repo}.git", d])
        if r.returncode:
            raise RuntimeError("clone failed")
    return d


def git(d, *a):
    r = run(["git", "-C", d, *a])
    if r.returncode:
        raise RuntimeError("git " + " ".join(a) + ": " + r.stderr[:100])
    return r.stdout.strip()


def before_sha(repo, pr, d, info):
    sha = info["merge_commit_sha"]
    parents = git(d, "rev-parse", sha + "^@").split()
    if len(parents) > 1 or info["commits"] == 1:
        return sha, parents[0]
    # One parent and several PR commits: squash or rebase merge.
    commits = gh(f"repos/{repo}/pulls/{pr}/commits?per_page=100")
    last = commits[-1]["commit"]["message"].splitlines()[0]
    if git(d, "log", "-1", "--format=%s", sha) == last:
        return sha, git(d, "rev-parse", f"{sha}~{info['commits']}")
    return sha, parents[0]


def scan(d, sha):
    tmp = tempfile.mkdtemp(prefix="gt_")
    try:
        arc = subprocess.Popen(["git", "-C", d, "archive", sha], stdout=subprocess.PIPE)
        subprocess.run(["tar", "-x", "-C", tmp], stdin=arc.stdout, check=True)
        arc.wait()
        if arc.returncode:
            raise RuntimeError("archive failed")
        r = run([ASCORE, "--json", tmp])
        return json.loads(r.stdout)
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


def m(rep, name):
    return rep["metrics"][name]["score"]


def main():
    rows = [l.rstrip("\n").split("\t") for l in open(sys.argv[1]) if l.strip()]
    out_path = os.path.join(HERE, "results.csv")
    done = set()
    if os.path.exists(out_path):
        done = {(r["set"], r["repo"], r["pr"]) for r in csv.DictReader(open(out_path))}
    new = not os.path.exists(out_path)
    out = open(out_path, "a", newline="")
    w = csv.writer(out)
    if new:
        w.writerow(COLS)
    skip = open(os.path.join(HERE, "skipped.tsv"), "a")
    for s, repo, pr, title in rows:
        if (s, repo, pr) in done:
            continue
        try:
            info = gh(f"repos/{repo}/pulls/{pr}")
            d = clone(repo)
            after, before = before_sha(repo, pr, d, info)
            ra, rb = scan(d, after), scan(d, before)
            fb, fa = rb["counts"]["files"], ra["counts"]["files"]
            if min(fa, fb) < 20:
                raise RuntimeError(f"fewer than 20 files ({fb}/{fa})")
            cb, ca = rb["counts"], ra["counts"]
            w.writerow([s, repo, pr, title, before, after, fb, fa, rb["score"], ra["score"],
                        ra["score"] - rb["score"], m(ra, "acyclicity") - m(rb, "acyclicity"),
                        cb["cycles"], ca["cycles"], cb["files_in_cycles"], ca["files_in_cycles"],
                        m(ra, "modularity") - m(rb, "modularity"),
                        m(ra, "coupling") - m(rb, "coupling")])
            out.flush()
            print("ok", s, repo, pr, ra["score"] - rb["score"], flush=True)
        except Exception as e:
            skip.write(f"{s}\t{repo}\t{pr}\t{e}\n")
            skip.flush()
            print("skip", s, repo, pr, e, flush=True)


main()
