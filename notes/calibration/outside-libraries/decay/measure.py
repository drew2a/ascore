#!/usr/bin/env python3
"""Measures the candidates of ../protocol-decay.md before and after each pull request or commit.

Usage: measure.py SCRATCH OLD_SCRATCH... STEP
STEP is one of
  old     the sets of ../direct/results.csv and the named cases of ../direct/results-stage1.csv, writes results-old.csv
  trees   reads the graphs of the four new lists and writes isolated.tsv and skipped.tsv, without computing a candidate
  values  computes the candidates from the graphs that the step trees left, writes results.csv
SCRATCH keeps the new clones, and one report for each row in reports-decay/ with the imports of every package.
OLD_SCRATCH are the scratch directories of the earlier runs, whose clones are used for the step old."""
import csv, json, os, shutil, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from decay import NAMES, values

sys.path.insert(0, f"{HERE}/../direct")
from measure import ASCORE, NO_LFS, SCRATCH, STEP, commits, fetched, run

NAMED = {("datarobot-oss/cli", "460"), ("Ethernal-Tech/blade-legacy", "112"), ("rusq/slackdump", "493"), ("mini-maxit/backend", "180"),
         ("gork-labs/gork", "2"), ("danmestas/EdgeSync", "23")}


def scan(git_dir, sha, metrics):
    tmp = tempfile.mkdtemp(prefix="cal_", dir=SCRATCH)
    try:
        archive = subprocess.Popen(["git", "-C", git_dir, *NO_LFS, "archive", sha], stdout=subprocess.PIPE)
        subprocess.run(["tar", "-x", "-C", tmp], stdin=archive.stdout, check=True)
        if archive.wait():
            raise RuntimeError(f"git archive {sha} failed")
        tree = json.loads(run(sys.executable, "-I", "-B", f"{HERE}/../isolation/isolation.py", tmp, "--packages"))
        report = {"go_files": tree["go_files"], "libraries": tree["libraries"],
                  "per_package": {d: {"imports": p["imports"], "uses": p["uses"]} for d, p in tree["per_package"].items()}}
        if metrics:
            report["metrics"] = {k: m["score"] for k, m in json.loads(run(ASCORE, "--json", tmp))["metrics"].items()}
        return report
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


def measure(row):
    kind, repo, number, before, after, metrics = row
    path = f"{SCRATCH}/reports-decay/{kind}-{repo.replace('/', '_')}-{number}.json"
    os.makedirs(os.path.dirname(path), exist_ok=True)
    if os.path.exists(path):
        with open(path) as file:
            return json.load(file)
    try:
        if not before:
            before, after = commits("E2" if kind in ("E3", "B6") else kind, repo, number)
        clone = fetched(kind, repo, number, before, after)
        b, a = scan(clone, before, False), scan(clone, after, metrics)
        if min(b["go_files"], a["go_files"]) < 20:
            raise RuntimeError("fewer than 20 Go files")
        if not b["per_package"] or not a["per_package"]:
            raise RuntimeError("no go.mod")
        result = [[kind, repo, number, before, after], b, a, None]
    except Exception as error:
        return [row, None, None, str(error).replace("\n", " ")]
    with open(path, "w") as file:
        json.dump(result, file)
    return result


def listed():
    for name in ("listE3.tsv", "listB6.tsv", "listC6.tsv"):
        for line in open(f"{HERE}/{name}"):
            kind, repo, number, _, *shas = line.rstrip("\n").split("\t")
            yield [kind, repo, number, *(shas or (None, None)), kind == "C6"]
    seen = set()
    for line in open(f"{HERE}/listS5.tsv"):
        kind, repo, sha, parent, files = line.rstrip("\n").split("\t")
        if files != "0" or repo not in seen:
            yield [kind, repo, sha[:8], parent, sha, repo not in seen]
        seen.add(repo)


def moved(b, a):
    """Packages in both trees that lost and that gained a direct import of an outside library, packages that came and that went."""
    p, q = b["per_package"], a["per_package"]
    both = p.keys() & q.keys()
    return [sum(bool(set(p[d]["imports"]) - set(q[d]["imports"])) for d in both), sum(bool(set(q[d]["imports"]) - set(p[d]["imports"])) for d in both),
            len(q.keys() - p.keys()), len(p.keys() - q.keys())]


if __name__ == "__main__":
    if STEP == "old":
        rows = [[r["set"], r["repository"], r["number"], r["before_sha"], r["after_sha"], False]
                for name in ("results.csv", "results-stage1.csv") for r in csv.DictReader(open(f"{HERE}/../direct/{name}"))
                if (name == "results.csv" and r["set"] != "S4") or (r["repository"], r["number"]) in NAMED]
    else:
        rows = list(listed())
    with ThreadPoolExecutor(8) as pool:
        results = list(pool.map(measure, rows))
    done, skips = [r for r in results if not r[3]], ["\t".join([*r[0][:3], r[3]]) + "\n" for r in results if r[3]]
    if STEP == "trees":
        with open(f"{HERE}/isolated.tsv", "w") as file:
            file.write("repository\tnumber\tlost\tgained\tnew_packages\tgone_packages\tisolated\n")
            for row, b, a, _ in done:
                if row[0] == "E3":
                    m = moved(b, a)
                    file.write("\t".join(map(str, [*row[1:3], *m, "yes" if m[0] and not m[1] else "no"])) + "\n")
        with open(f"{HERE}/skipped.tsv", "w") as file:
            file.writelines(skips)
        sys.exit()
    if STEP == "old":
        print(*skips, sep="", end="")
    metrics = sorted({m for _, _, a, _ in done for m in a.get("metrics", {})})
    with open(f"{HERE}/results{'-old' if STEP == 'old' else ''}.csv", "w", newline="") as file:
        table = csv.writer(file, lineterminator="\n")
        table.writerow(["set", "repository", "number", "before_sha", "after_sha", *[f"{n}_{side}" for n in NAMES for side in ("before", "after")],
                        "packages_before", "packages_after", "libraries_before", "libraries_after", "lost", "gained", "new_packages", "gone_packages",
                        *[f"{m}_after" for m in metrics]])
        for row, b, a, _ in done:
            x = [values(*({d: p[key] for d, p in side["per_package"].items()} for key in ("imports", "uses"))) for side in (b, a)]
            table.writerow([*row, *[v[n] for n in NAMES for v in x], len(b["per_package"]), len(a["per_package"]), b["libraries"], a["libraries"],
                            *moved(b, a), *["" if a.get("metrics", {}).get(m) is None else a["metrics"][m] for m in metrics]])
