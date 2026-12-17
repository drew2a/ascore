"""Facts before and after every pull request of a list.
Usage: prs.py <scratch folder> <ascore with the facts command> <list.tsv>
Columns: set, repository, number, title, stars, merge commit.
Before is the first parent of the merge commit."""
import concurrent.futures as cf, gzip, json, os, shutil, subprocess, sys, tempfile

WORK, ASCORE, LIST = sys.argv[1:4]
OUT = os.path.join(WORK, "prs")
os.makedirs(OUT, exist_ok=True)


def gh(path):
    r = subprocess.run(["gh", "api", path], capture_output=True, text=True)
    if r.returncode:
        raise RuntimeError(r.stderr.strip()[:100])
    return json.loads(r.stdout)


def facts(repo, sha, out):
    tmp = tempfile.mkdtemp(prefix="tree_", dir=WORK)
    try:
        ball, tree = os.path.join(tmp, "ball.tgz"), os.path.join(tmp, "tree")
        os.mkdir(tree)
        subprocess.run(["curl", "-sfL", "--max-time", "300", "-o", ball,
                        f"https://codeload.github.com/{repo}/tar.gz/{sha}"], check=True)
        subprocess.run(["tar", "-xzf", ball, "-C", tree, "--strip-components", "1"], stderr=subprocess.DEVNULL, check=True)
        r = subprocess.run([ASCORE, "facts", tree], capture_output=True, timeout=200)
        if r.returncode:
            raise RuntimeError("ascore: " + r.stderr.decode()[:80])
        with gzip.open(out + ".part", "wb", compresslevel=4) as f:
            f.write(r.stdout)
        os.rename(out + ".part", out)
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


def job(row):
    kind, repo, number, title, stars, sha = row
    base = os.path.join(OUT, f"{kind}@{repo.replace('/', '__')}@{number}")
    try:
        if not sha:
            sha = gh(f"repos/{repo}/pulls/{number}")["merge_commit_sha"]
        if not os.path.exists(base + "@after.gz"):
            before = gh(f"repos/{repo}/commits/{sha}?per_page=1")["parents"][0]["sha"]
            facts(repo, before, base + "@before.gz")
            facts(repo, sha, base + "@after.gz")
        return row, "ok"
    except Exception as e:
        return row, "error " + str(e)[:120]


rows = [line.rstrip("\n").split("\t") for line in open(LIST)]
with cf.ThreadPoolExecutor(5) as pool, open(os.path.join(WORK, "prs.log"), "a") as log:
    for row, said in pool.map(job, rows):
        print(*row[:3], said, sep="\t", file=log, flush=True)
