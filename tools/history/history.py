# /// script
# requires-python = ">=3.11"
# dependencies = ["ascore", "matplotlib==3.10.8"]
# ///
"""Draw how the ascore number of a git repository moved over its history.

The number has no meaning as a grade. Only its change inside one repository
means something, so the chart shows change since the first measured commit and
never prints an absolute score.
"""
import argparse, csv, json, shutil, subprocess, sys, tempfile
from datetime import datetime, timezone
from pathlib import Path

import matplotlib
matplotlib.use("Agg")
import matplotlib.dates as mdates
import matplotlib.pyplot as plt

# Fixed salt, no embedded fonts, no date: the same data gives the same bytes.
matplotlib.rcParams["svg.hashsalt"] = "ascore-history"
matplotlib.rcParams["svg.fonttype"] = "none"
matplotlib.rcParams["font.family"] = "sans-serif"
matplotlib.rcParams["font.sans-serif"] = ["Helvetica", "Arial", "DejaVu Sans"]

SUB = ["acyclicity", "modularity", "coupling", "fan_out", "depth", "main_sequence"]
COUNTS = ["files", "cycles", "files_in_cycles", "god_files", "directories"]
# Okabe-Ito palette: distinguishable with the common kinds of colour blindness.
COLORS = ["#0072B2", "#E69F00", "#009E73", "#CC79A7", "#56B4E9", "#D55E00"]
STYLES = ["-", "--", "-.", ":", "-", "--"]


def run(cmd, cwd=None):
    return subprocess.run(cmd, cwd=cwd, check=True, capture_output=True, text=True).stdout


def utc(ts):
    return datetime.fromtimestamp(int(ts), timezone.utc)


def measure(repo, ascore, sha):
    """Return the ascore report of one commit, or None if ascore gives it no score."""
    tree = tempfile.mkdtemp(prefix="ascore-tree-")
    try:
        arc = subprocess.Popen(["git", "archive", sha], cwd=repo, stdout=subprocess.PIPE)
        subprocess.run(["tar", "-x", "-C", tree], stdin=arc.stdout, check=True)
        arc.stdout.close()
        if arc.wait():
            raise RuntimeError(f"git archive failed for {sha}")
        # ascore exits non-zero on some conditions but still prints the report.
        res = subprocess.run([ascore, "--json", tree], capture_output=True, text=True)
        if not res.stdout.strip():
            raise RuntimeError(f"ascore printed no report for {sha}: {res.stderr.strip()}")
        report = json.loads(res.stdout)
        # No files, or too few of them joined by imports: ascore prints no score.
        return report if report["counts"]["files"] and report["score"] is not None else None
    finally:
        shutil.rmtree(tree, ignore_errors=True)


def choose_commits(repo, step):
    """Return [(sha, utc datetime)] oldest first."""
    if step == "tag":
        tags = run(["git", "tag", "--merged", "HEAD"], repo).split()
        if not tags:
            return []
        lines = run(["git", "log", "--no-walk", "--format=%H %ct", *tags], repo).splitlines()
        found = {l.split()[0]: utc(l.split()[1]) for l in lines}
        return sorted(found.items(), key=lambda kv: kv[1])
    chosen, seen = [], set()
    # Newest first, so the first commit seen in a period is its last commit.
    for line in run(["git", "log", "--first-parent", "--format=%H %ct", "HEAD"], repo).splitlines():
        sha, ts = line.split()
        d = utc(ts)
        key = d.isocalendar()[:2] if step == "week" else (d.year, d.month)
        if key not in seen:
            seen.add(key)
            chosen.append((sha, d))
    return chosen[::-1]


def row(sha, d, rep):
    m = rep["metrics"]
    return {"commit": sha, "date": d.strftime("%Y-%m-%d"), "score": rep["score"],
            **{k: m[k]["score"] for k in SUB}, **{k: rep["counts"][k] for k in COUNTS}}


def find_cause(repo, ascore, a, b, delta):
    """Find the commit between a and b that moved the score most in the direction of delta.

    Returns (sha, subject), or None when the range is too long to search or no
    single commit explains the step: the best one must cover half of delta."""
    scores = {}

    def score(sha):
        if sha not in scores:
            rep = measure(repo, ascore, sha)
            scores[sha] = rep and rep["score"]
        return scores[sha]

    def biggest(rng, sign):
        shas = run(["git", "rev-list", "--first-parent", "--reverse", rng], repo).split()
        if not shas or len(shas) > 200:
            return None
        # Each commit is compared with its own first parent, so the search
        # works the same on the default branch and inside a merged branch.
        # A move the other way is no cause of a step, so it is left out.
        moves = {}
        for sha in shas:
            parents = run(["git", "rev-list", "--parents", "-1", sha], repo).split()[1:]
            if parents and score(sha) is not None and score(parents[0]) is not None:
                move = (score(sha) - score(parents[0])) * sign
                if move > 0:
                    moves[sha] = move
        return max(moves, key=moves.get) if moves else None

    def move_of(sha):
        return score(sha) - score(run(["git", "rev-list", "--parents", "-1", sha], repo).split()[1])

    sign = 1 if delta > 0 else -1
    best = biggest(f"{a}..{b}", sign)
    if best and abs(move_of(best)) < abs(delta) / 2:
        return None
    # A merge commit says little about the cause. Look for it on the branch
    # the merge brought in, and keep the merge when that branch is too long.
    while best:
        parents = run(["git", "rev-list", "--parents", "-1", best], repo).split()[1:]
        merge_sign = 1 if move_of(best) > 0 else -1
        inner = len(parents) > 1 and biggest(f"{parents[0]}..{parents[1]}", merge_sign)
        # A commit of the branch that moved the score far less than the step
        # is no cause of it either: then the merge as a whole is.
        if not inner or abs(move_of(inner)) < abs(delta) / 2:
            break
        best = inner
    return best and (best, run(["git", "log", "-1", "--format=%s", best], repo).strip())


def short(text, n=50):
    return text if len(text) <= n else text[: n - 1].rstrip() + "…"


def draw(rows, steps, name, version, score_version, step, out_files, mark=None):
    dates = [datetime.strptime(r["date"], "%Y-%m-%d") for r in rows]
    base = rows[0]["score"]
    fig, (top, bot) = plt.subplots(2, 1, figsize=(9, 7), sharex=True, facecolor="white",
                                   gridspec_kw={"height_ratios": [1.3, 1]})
    y = [r["score"] - base for r in rows]
    top.axhline(0, color="#888888", lw=0.6)
    if mark:
        start, end = (datetime.strptime(day, "%Y-%m-%d") for day in mark)
        for panel in (top, bot):
            if (end - start).days < 20:
                panel.axvline(start, color="#D55E00", lw=1.2, alpha=0.6)
            else:
                panel.axvspan(start, end, color="#D55E00", alpha=0.12, lw=0)
    top.plot(dates, y, color="#222222", lw=1.8)
    top.set_ylabel("change in ascore, points")
    # Each step gets a number on the line and a text row above the chart. Long
    # commit subjects in the plot area ran into the line and off the edges.
    for n, (i, delta, label) in enumerate(steps, 1):
        top.annotate(str(n), (dates[i], y[i]), xytext=(0, 18 if delta > 0 else -18),
                     textcoords="offset points", ha="center", va="center", fontsize=8, fontweight="bold",
                     color="#222222", arrowprops={"arrowstyle": "-", "color": "#888888", "lw": 0.7},
                     # A white disc keeps the number readable where the line passes behind it.
                     bbox={"boxstyle": "circle,pad=0.25", "fc": "white", "ec": "#888888", "lw": 0.7})
        fig.text(0.01, 0.945 - 0.025 * n, f"{n}  {label}", fontsize=8, color="#222222")
    top.margins(y=0.3)
    bot.axhline(0, color="#888888", lw=0.6)
    for k, c, s in zip(SUB, COLORS, STYLES):
        pts = [(d, r[k]) for d, r in zip(dates, rows) if r[k] is not None]
        if pts:
            b0 = pts[0][1]
            bot.plot([p[0] for p in pts], [p[1] - b0 for p in pts], color=c, ls=s, lw=1.5,
                     label=k.replace("_", " "))
    bot.set_ylabel("change in sub-metric (each is 0 to 1)")
    bot.legend(ncol=3, fontsize=8, frameon=False, loc="upper center",
               bbox_to_anchor=(0.5, -0.12))
    for ax in (top, bot):
        ax.grid(axis="y", color="#e5e5e5", lw=0.5)
        for side in ("top", "right"):
            ax.spines[side].set_visible(False)
    loc = mdates.AutoDateLocator(minticks=4, maxticks=8)
    bot.xaxis.set_major_locator(loc)
    bot.xaxis.set_major_formatter(mdates.ConciseDateFormatter(loc))
    fig.suptitle(f"{name}: architecture trend, {rows[0]['date']} to {rows[-1]['date']}",
                 fontsize=12, x=0.01, ha="left")
    fig.text(0.99, 0.01, f"ascore {version}, score_version {score_version}, one point per "
             f"{step}, change since the first point", ha="right", fontsize=7, color="#888888")
    fig.tight_layout(rect=(0, 0.02, 1, 0.945 - 0.025 * len(steps)))
    for f in out_files:
        fig.savefig(f, metadata={"Date": None} if str(f).endswith(".svg") else None, dpi=110)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("repo", help="git URL or path to a local clone")
    p.add_argument("--ascore", default="ascore")
    p.add_argument("--step", choices=["week", "month", "tag"], default="month")
    p.add_argument("--work", help="directory for clones (default: a temporary one)")
    p.add_argument("--out", default=".")
    p.add_argument("--png", action="store_true")
    p.add_argument("--annotate", type=int, default=3)
    p.add_argument("--name")
    p.add_argument("--since", metavar="YYYY-MM-DD")
    p.add_argument("--until", metavar="YYYY-MM-DD")
    p.add_argument("--mark", nargs=2, metavar=("START", "END"))
    a = p.parse_args()

    is_url = "://" in a.repo or a.repo.startswith("git@")
    tmp = None
    if is_url:
        slug = a.repo.rstrip("/").removesuffix(".git")
        short_name = slug.rsplit("/", 1)[-1]
        title = a.name or "/".join(slug.split("/")[-2:])
        if a.work:
            work = Path(a.work)
            work.mkdir(parents=True, exist_ok=True)
        else:
            work = tmp = Path(tempfile.mkdtemp(prefix="ascore-clones-"))
        repo = work / short_name
        if not repo.exists():
            subprocess.run(["git", "clone", "--no-checkout", a.repo, str(repo)], check=True,
                           stderr=sys.stderr)
    else:
        repo = Path(a.repo).resolve()
        short_name = repo.name
        title = a.name or repo.name
    repo = str(repo)
    try:
        rows, shas, version, score_version = [], [], None, None
        commits = [(sha, d) for sha, d in choose_commits(repo, a.step)
                   if (not a.since or f"{d:%Y-%m-%d}" >= a.since)
                   and (not a.until or f"{d:%Y-%m-%d}" <= a.until)]
        for n, (sha, d) in enumerate(commits, 1):
            rep = measure(repo, a.ascore, sha)
            if rep is None:
                print(f"[{n}/{len(commits)}] {d:%Y-%m-%d} {sha[:7]} not measured, skipped", file=sys.stderr)
                continue
            version, score_version = rep["ascore"], rep["score_version"]
            rows.append(row(sha, d, rep))
            print(f"[{n}/{len(commits)}] {d:%Y-%m-%d} {sha[:7]} measured", file=sys.stderr)
        if len(rows) < 2:
            sys.exit("fewer than two measurable commits")

        out = Path(a.out)
        out.mkdir(parents=True, exist_ok=True)
        with open(out / f"{short_name}.csv", "w", newline="") as f:
            w = csv.writer(f)
            cols = ["commit", "date", "score", *SUB, *COUNTS]
            w.writerow(cols)
            for r in rows:
                w.writerow(["" if r[c] is None else r[c] for c in cols])

        # The biggest steps, at least 100 points, each traced to the commit behind it.
        jumps = sorted(range(1, len(rows)), key=lambda i: -abs(rows[i]["score"] - rows[i - 1]["score"]))
        steps = []
        for i in [i for i in jumps if abs(rows[i]["score"] - rows[i - 1]["score"]) >= 100][: a.annotate]:
            delta = rows[i]["score"] - rows[i - 1]["score"]
            cause = find_cause(repo, a.ascore, rows[i - 1]["commit"], rows[i]["commit"], delta)
            if cause:
                text = f"{cause[0][:7]} {short(cause[1])}"
            else:
                text = f"{rows[i]['date']}"
            print(f"step: {rows[i]['date']} {delta:+d} {text}", file=sys.stderr)
            steps.append((i, delta, f"{delta:+d}  {text}"))
        files = [out / f"{short_name}.svg"] + ([out / f"{short_name}.png"] if a.png else [])
        draw(rows, steps, title, version, score_version, a.step, files, a.mark)
    finally:
        if tmp:
            shutil.rmtree(tmp, ignore_errors=True)


main()
