#!/usr/bin/env python3
"""Runs the tools of protocol.md on merged pull requests, before and after.

Usage: measure.py ASCORE TOOLS SCRATCH OUTPUT.jsonl LIST.tsv ... [--jobs N] [--tool NAME] ...

A list has no header. Its columns: set, language, repository, number (or the
name of a reference case), title, and optionally the commits before and after. TOOLS is the folder that
tools/speed/compare/install.sh filled.

A run adds to OUTPUT and skips what is already there. To run something again,
delete its lines, a "not fetched" line included."""
import argparse, json, os, shutil, signal, subprocess, threading, time, zlib
from concurrent.futures import ThreadPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
CYCLE_RULE = os.path.normpath(f"{HERE}/../../../tools/speed/compare/depcruise-cycles.json")
LIMIT = 600
EXTENSIONS = {
    "typescript": (".ts", ".tsx", ".mts", ".cts", ".js", ".jsx", ".mjs", ".cjs"),
    "python": (".py",),
    "rust": (".rs",),
}
NOT_SOURCES = {"node_modules", "vendor", "target", ".git"}
# A clone must not download the files kept in Git LFS.
NO_LFS = ["-c", "filter.lfs.smudge=", "-c", "filter.lfs.process=", "-c", "filter.lfs.required=false"]

parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
for name in ("ascore", "tools", "scratch", "output"):
    parser.add_argument(name, type=os.path.abspath)
parser.add_argument("lists", nargs="+")
parser.add_argument("--jobs", type=int, default=2)
parser.add_argument("--tool", action="append")
args = parser.parse_args()


# A reader takes the output of its tool, parsed from JSON, and returns the fields it adds to the line.

def ascore(report):
    return {"number": report["score"], "cycles": report["counts"]["cycles"]}


def sentrux(report):
    # "Quality: 4893" on the screen is quality_signal times 10,000.
    return {"number": round(report["quality_signal"] * 10_000), "cycles": report["cycle_count"]}


def architect(report):
    # score.overall is the "ARCHITECTURE SCORE". Its cycles are anti-patterns of that name.
    report = report["report"]
    return {"number": report["score"]["overall"], "cycles": sum(a["name"] == "Circular Dependency" for a in report["antiPatterns"])}


def archy(report):
    # overall is the "archy score", and cycle_count stands beside its acyclicity.
    return {"number": report["overall"], "cycles": report["inputs"]["cycle_count"]}


def pyscn(report):
    # summary.health_score is the "Health Score". The screen shows modules in cycles, and total_cycles counts the cycles.
    circular = ((report.get("system") or {}).get("dependency_analysis") or {}).get("circular_dependencies")
    return {"number": report["summary"]["health_score"], "cycles": circular and circular["total_cycles"]}


def fallow(report):
    # health_score.score is the "Health score", which the screen rounds. circular_dep_count is its "circular deps",
    # where it counts at most 20 cycles in one group of files that import each other.
    return {"number": report["health_score"]["score"], "cycles": report["vital_signs"]["circular_dep_count"]}


def trellis(report):
    # score.index is the "sloppiness index". import-cycle.groups is the count of cycles in its list of metrics.
    note = f"{report['completeness']}, {report['sourceCoverage']['production']['files']} production files"
    return {"number": report["score"]["index"], "cycles": report["metrics"]["import-cycle.groups"].get("value"),
            "detail": note + (", partial index" if report["score"]["partial"] else "")}


def unknot(report):
    # knots is the "knot index". Under 50 files the screen says "not graded" and shows no index, so none is taken.
    if report["grade"] == "n/a":
        return {"detail": f"not graded, {report['files']} files, knots {report['knots']} in the JSON"}
    return {"number": report["knots"], "grade": report["grade"]}


def madge(report):
    # The length of the list is "Found N circular dependencies".
    return {"cycles": len(report)}


def dependency_cruiser(report):
    # "N dependency violations", where the only rule is no-circular. It counts imports that lie on a cycle.
    return {"cycles": len(report["summary"]["violations"])}


def deslop_please(report):
    # Its "error[module-cycle]" findings.
    return {"cycles": sum(d["lint"] == "module-cycle" for d in report["diagnostics"])}


def codeint(report):
    # The findings under import_cycles, of production, test and generated code together.
    counts = {}
    for metric in ("import_cycles", "package_cycles"):
        found = {name: len(s[metric]["findings"]) + s[metric].get("findings_left_out", 0)
                 for name, s in report["source_sets"].items() if metric in s}
        counts[metric] = sum(found.values()) if found else None
    return {"cycles": counts["import_cycles"], "detail": f"package cycles, counted apart: {counts['package_cycles']}"}


def smackdebt(report):
    # Its "circular dependency" findings between files. Those between packages are of another kind.
    kinds = [finding["kind"] for finding in report["architecture_findings"]]
    return {"cycles": kinds.count("file_cycle"),
            "detail": f"package cycles, counted apart: {kinds.count('package_cycle')}; graph {report['graph_evidence']['status']}"}


T = args.tools
ALL = ("typescript", "python", "rust")
# name: languages, reader, command, and where it differs from the usual:
#   exits   the exit codes of a good run (0)
#   env     what is added to the environment
#   report  the file with the JSON (standard output)
# {repo} is the clone and the working directory. {out} is a folder outside it.
TOOLS = {
    "ascore": (ALL, ascore, [args.ascore, ".", "--json"], {}),
    "sentrux": (ALL, sentrux, [f"{T}/sentrux/bin/sentrux", "gate", "--save", "{repo}"],
                {"env": {"HOME": f"{T}/sentrux/home"}, "report": "{repo}/.sentrux/baseline.json"}),
    "architect": (ALL, architect, ["node", f"{T}/architect/packages/architect/dist/src/adapters/cli.js", "analyze", "{repo}",
                                   "--format", "json", "--output", "{out}/architect.json"], {"report": "{out}/architect.json"}),
    "archy": (("python",), archy, [f"{T}/archy/bin/archy", "score", "--format", "json", "{repo}"], {}),
    "pyscn": (("python",), pyscn, [f"{T}/pyscn/bin/pyscn", "analyze", "--json", "--output", "-", "."], {}),
    "fallow": (("typescript",), fallow, [f"{T}/fallow/node_modules/.bin/fallow", "health", "--no-cache", "--format", "json"], {"exits": (0, 1)}),
    "trellis": (("typescript",), trellis, [f"{T}/bun/node_modules/.bin/bun", f"{T}/trellis/src/cli/main.ts", "audit", "{repo}", "--json"], {}),
    "unknot": (("typescript",), unknot, [f"{T}/unknot/node_modules/.bin/unknot", "--score", "--json", "{repo}"], {}),
    "madge": (("typescript",), madge, [f"{T}/madge/node_modules/.bin/madge", "--extensions", "ts,tsx,js,jsx,mts,cts,mjs,cjs", "--no-spinner", "--circular", "--json", "."],
              {"exits": (0, 1)}),
    "dependency-cruiser": (("typescript",), dependency_cruiser, [f"{T}/dependency-cruiser/node_modules/.bin/depcruise", "--config", CYCLE_RULE,
                                                                 "--output-type", "json", "."], {}),
    "deslop-please": (ALL, deslop_please, [f"{T}/deslop-please/deslop-please", "--json"], {"exits": (0, 1)}),
    "codeint": (ALL, codeint, [f"{T}/codeint/node_modules/.bin/codeint", "check", "{repo}", "--all", "--format", "json"], {}),
    "smackdebt": (ALL, smackdebt, [f"{T}/smackdebt/smackdebt-aarch64-apple-darwin/smackdebt", "--json", "{repo}"], {}),
}
if unknown := set(args.tool or ()) - set(TOOLS):
    parser.error(f"no such tool: {', '.join(unknown)}")

lock = threading.Lock()  # held to write a line, and to stop
running = set()


def stop(*_):
    # The lock is not given back: a tool killed here must not be recorded as failed.
    lock.acquire()
    for process in list(running):
        try:
            os.killpg(process.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
    os._exit(1)


def write(line):
    with lock:
        output.write(json.dumps(line, ensure_ascii=False) + "\n")
        output.flush()


def run(*command):
    # Without a prompt and with a limit, so that a repository that is gone cannot hold a worker for ever.
    r = subprocess.run(command, capture_output=True, text=True, stdin=subprocess.DEVNULL, timeout=LIMIT,
                       env={**os.environ, "GIT_TERMINAL_PROMPT": "0"})
    if r.returncode:
        raise RuntimeError(f"{command[0]} {command[-1]}: {r.stderr.strip()[:200]}")
    return r.stdout


def api(path):
    return json.loads(run("gh", "api", path))


def commits(repo, number):
    info = api(f"repos/{repo}/pulls/{number}")
    after = info["merge_commit_sha"]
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


def count_sources(folder, language):
    count = 0
    for _, dirs, names in os.walk(folder):
        dirs[:] = [d for d in dirs if d not in NOT_SOURCES]
        count += sum(n.endswith(EXTENSIONS[language]) and not n.endswith(".d.ts") for n in names)
    return count


def run_tool(name, repo, out):
    _, reader, command, options = TOOLS[name]
    fill = lambda text: text.replace("{repo}", repo).replace("{out}", out)
    # rustup would otherwise install the compiler that a repository pins.
    env = {**os.environ, "RUSTUP_AUTO_INSTALL": "0", **options.get("env", {})}
    result = {"status": "ok", "number": None, "cycles": None, "grade": None, "seconds": None, "detail": None}
    shutil.rmtree(out, ignore_errors=True)
    os.mkdir(out)
    start = time.monotonic()
    # The output goes to files: Node drops what is left in a pipe when it exits.
    with open(f"{out}/stdout", "wb") as stdout, open(f"{out}/stderr", "wb") as stderr:
        with lock:
            try:
                process = subprocess.Popen([fill(c) for c in command], cwd=repo, env=env, stdin=subprocess.DEVNULL,
                                           stdout=stdout, stderr=stderr, start_new_session=True)
            except OSError as error:
                # A tool that is not installed is that tool's failure, not the pull request's.
                return {**result, "status": "failed", "detail": f"not started, {error!r}"}
            running.add(process)
        try:
            code = process.wait(LIMIT)
        except subprocess.TimeoutExpired:
            os.killpg(process.pid, signal.SIGKILL)
            code = process.wait()
            result["status"] = "over the limit"
        running.discard(process)
    result["seconds"] = round(time.monotonic() - start, 2)
    if result["status"] != "ok":
        return result
    try:
        if code not in options.get("exits", (0,)):
            raise RuntimeError("bad exit code")
        with open(fill(options.get("report", "{out}/stdout"))) as report:
            result.update(reader(json.load(report)))
        if result["number"] is None and result["cycles"] is None:
            result["status"] = "no number"
    except Exception as error:
        lines = open(f"{out}/stderr", errors="replace").read().strip().splitlines()
        result.update(status="failed", detail=f"exit {code}, {error!r}: {lines[-1][:300] if lines else ''}")
    return result


def measure(row):
    kind, language, repo, number, title, *shas = row
    key = {"set": kind, "language": language, "repository": repo, "pull_request": number}
    names = [n for n, tool in TOOLS.items() if language in tool[0] and (not args.tool or n in args.tool)]
    missing = {side: [n for n in names if (repo, number, side, n) not in done] for side in ("before", "after")}
    if (repo, number, None, None) in done or not any(missing.values()):
        return
    # The folder has a neutral name, because a tool may leave out paths with a word such as "test".
    clone = f"{args.scratch}/pr-{zlib.crc32(f'{repo}#{number}'.encode()):08x}"
    git = lambda *command: run("git", *NO_LFS, "-C", clone, *command)
    shutil.rmtree(clone, ignore_errors=True)
    try:
        before, after = shas if len(shas) == 2 and all(shas) else commits(repo, number)
        run("git", "init", "-q", clone)
        git("fetch", "-q", "--depth", "1", f"https://github.com/{repo}.git", before, after)
        for side, sha in (("before", before), ("after", after)):
            if not missing[side]:
                continue
            git("checkout", "-q", "-f", sha)
            sources = count_sources(clone, language)
            for name in missing[side]:
                result = run_tool(name, clone, f"{clone}.out")
                write({**key, "side": side, "commit": sha, "source_files": sources, "tool": name, **result})
                # No tool may see what another one wrote.
                git("clean", "-fdxq")
                git("checkout", "-q", "-f", sha)
        print(f"{repo}#{number} done", flush=True)
    except Exception as error:
        # A commit that cannot be fetched or checked out. A tool that fails is recorded in run_tool.
        write({**key, "status": "not fetched", "detail": str(error)})
    finally:
        shutil.rmtree(clone, ignore_errors=True)
        shutil.rmtree(f"{clone}.out", ignore_errors=True)


os.makedirs(args.scratch, exist_ok=True)
done = set()
if os.path.exists(args.output):
    with open(args.output, "rb+") as old:
        text = old.read()
        # A run that was killed while it wrote may have left half a line.
        old.truncate(text.rfind(b"\n") + 1)
    for line in map(json.loads, text[:text.rfind(b"\n") + 1].splitlines()):
        done.add((line["repository"], line["pull_request"], line.get("side"), line.get("tool")))
rows = [line.rstrip("\n").split("\t") for path in args.lists for line in open(path)]
signal.signal(signal.SIGINT, stop)
signal.signal(signal.SIGTERM, stop)
with open(args.output, "a") as output, ThreadPoolExecutor(args.jobs) as pool:
    for _ in pool.map(measure, rows):
        pass
