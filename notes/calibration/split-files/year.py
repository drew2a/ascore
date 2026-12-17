"""Facts of well-known repositories at four dates, a year apart.
Usage: year.py <scratch folder> <ascore with the facts command>
The repositories are the most starred ones; nothing about splits is looked at."""
import concurrent.futures as cf, gzip, json, os, shutil, subprocess, sys, tempfile

WORK, ASCORE = sys.argv[1:3]
DATES = ("2023-12-15", "2024-12-15", "2025-12-15", "2026-12-15")
OUT = os.path.join(WORK, "year")
os.makedirs(OUT, exist_ok=True)


def gh(path):
    r = subprocess.run(["gh", "api", path], capture_output=True, text=True)
    if r.returncode:
        raise RuntimeError(r.stderr.strip()[:100])
    return json.loads(r.stdout)


def choose():
    """The most starred TypeScript and Python repositories created before 2023, of 10 to 600 MB."""
    path = os.path.join(WORK, "year-repos.json")
    if os.path.exists(path):
        return json.load(open(path))
    chosen = []
    for language in ("TypeScript", "Python"):
        for page in (1, 2):
            q = f"language:{language}+created:<2023-01-01+size:10000..600000+archived:false+pushed:>2026-11-01"
            found = gh(f"search/repositories?q={q}&sort=stars&order=desc&per_page=50&page={page}")["items"]
            chosen += [(r["full_name"], language, r["stargazers_count"]) for r in found]
    json.dump(chosen, open(path, "w"))
    return chosen


def facts(repo, date):
    out = os.path.join(OUT, f"{repo.replace('/', '__')}@{date}.gz")
    if os.path.exists(out):
        return "have"
    commits = gh(f"repos/{repo}/commits?until={date}T00:00:00Z&per_page=1")
    if not commits:
        return "no commit"
    sha = commits[0]["sha"]
    tmp = tempfile.mkdtemp(prefix="tree_", dir=WORK)
    try:
        ball = os.path.join(tmp, "ball.tgz")
        tree = os.path.join(tmp, "tree")
        os.mkdir(tree)
        subprocess.run(["curl", "-sfL", "--max-time", "400", "-o", ball,
                        f"https://codeload.github.com/{repo}/tar.gz/{sha}"], check=True)
        subprocess.run(["tar", "-xzf", ball, "-C", tree, "--strip-components", "1"], stderr=subprocess.DEVNULL, check=True)
        r = subprocess.run([ASCORE, "facts", tree], capture_output=True, timeout=200)
        if r.returncode:
            return "failed " + r.stderr.decode()[:80]
        count = r.stdout.count(b'"path":')
        with gzip.open(out + ".part", "wb", compresslevel=4) as f:
            f.write(r.stdout)
        os.rename(out + ".part", out)
        return f"ok {sha[:10]} {count}"
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


def safe(job):
    try:
        return job, facts(*job)
    except Exception as e:
        return job, "error " + str(e)[:120]


jobs = [(repo, date) for repo, _, _ in choose() for date in DATES]
with cf.ThreadPoolExecutor(6) as pool, open(os.path.join(WORK, "year.log"), "a") as log:
    for job, said in pool.map(safe, jobs):
        print(*job, said, sep="\t", file=log, flush=True)
