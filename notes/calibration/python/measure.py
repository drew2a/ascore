#!/usr/bin/env python3
"""Measure ascore before/after for merged PRs.
Usage: measure.py list.tsv ...   (columns: set, repo, pr, title, stars; tab separated)
Scans each tree with three builds (base, nolazy, noinit) found in BIN.
Writes reports.jsonl, results.csv (base only) and skipped.tsv next to this script."""
import csv, json, os, shutil, subprocess, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
SCRATCH = "/private/tmp/claude-501/s/955614404641/scratchpad/pycal"
BIN = os.path.join(SCRATCH, "bin")
VARIANTS = ("base", "nolazy", "noinit")
COLS = ("set,repo,pr,title,stars,before_sha,after_sha,files_before,files_after,score_before,score_after,"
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
    d = os.path.join(SCRATCH, "clones", repo.replace("/", "__"))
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
    """Exports the tree of `sha` and returns {variant: report}."""
    tmp = tempfile.mkdtemp(prefix="gt_")
    try:
        arc = subprocess.Popen(["git", "-C", d, "archive", sha], stdout=subprocess.PIPE)
        subprocess.run(["tar", "-x", "-C", tmp], stdin=arc.stdout, check=True)
        arc.wait()
        if arc.returncode:
            raise RuntimeError("archive failed")
        reports = {}
        for v in VARIANTS:
            r = run([os.path.join(BIN, v), "--json", tmp])
            if r.returncode or not r.stdout.strip():
                raise RuntimeError(f"{v} failed (exit {r.returncode}): {r.stderr.strip()[:80]}")
            reports[v] = json.loads(r.stdout)
        return reports
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


def m(rep, name):
    return rep["metrics"][name]["score"]


def main():
    rows = [l.rstrip("\n").split("\t") for p in sys.argv[1:] for l in open(p) if l.strip()]
    out_path = os.path.join(HERE, "results.csv")
    jsonl_path = os.path.join(HERE, "reports.jsonl")
    done = set()
    if os.path.exists(jsonl_path):
        done = {(j["set"], j["repo"], str(j["pr"])) for j in map(json.loads, open(jsonl_path))}
    skipped_path = os.path.join(HERE, "skipped.tsv")
    if os.path.exists(skipped_path):
        done |= {tuple(l.split("\t")[:3]) for l in open(skipped_path)}
    new = not os.path.exists(out_path)
    out = open(out_path, "a", newline="")
    w = csv.writer(out)
    if new:
        w.writerow(COLS)
    jsonl = open(jsonl_path, "a")
    skip = open(skipped_path, "a")
    for s, repo, pr, title, stars in rows:
        if (s, repo, pr) in done:
            continue
        try:
            info = gh(f"repos/{repo}/pulls/{pr}")
            d = clone(repo)
            after, before = before_sha(repo, pr, d, info)
            sa, sb = scan(d, after), scan(d, before)
            ra, rb = sa["base"], sb["base"]
            fb, fa = rb["counts"]["files"], ra["counts"]["files"]
            if min(fa, fb) < 20:
                raise RuntimeError(f"fewer than 20 files ({fb}/{fa})")
            for v in VARIANTS:
                for side, sha, rep in (("before", before, sb[v]), ("after", after, sa[v])):
                    jsonl.write(json.dumps({"set": s, "repo": repo, "pr": int(pr), "title": title,
                                            "stars": int(stars), "before_sha": before, "after_sha": after,
                                            "variant": v, "side": side, "report": rep}) + "\n")
            jsonl.flush()
            cb, ca = rb["counts"], ra["counts"]
            w.writerow([s, repo, pr, title, stars, before, after, fb, fa, rb["score"], ra["score"],
                        None if None in (ra["score"], rb["score"]) else ra["score"] - rb["score"],
                        m(ra, "acyclicity") - m(rb, "acyclicity"),
                        cb["cycles"], ca["cycles"], cb["files_in_cycles"], ca["files_in_cycles"],
                        m(ra, "modularity") - m(rb, "modularity"),
                        m(ra, "coupling") - m(rb, "coupling")])
            out.flush()
            print("ok", s, repo, pr, ra["score"], rb["score"], flush=True)
        except Exception as e:
            skip.write(f"{s}\t{repo}\t{pr}\t{e}\n")
            skip.flush()
            print("skip", s, repo, pr, e, flush=True)


main()
