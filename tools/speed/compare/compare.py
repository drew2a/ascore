#!/usr/bin/env python3
"""Times ascore beside the similar tools on the repositories of ../budgets.tsv.

Usage: compare.py <ascore binary> <tools folder> <work folder>
                  [--only <repository name>]... [--tool <name>]...

The tools folder is the one install.sh filled. The work folder gets the
repositories (repos/), the tools' own output (out/), the hyperfine reports
(hyperfine/), results.tsv and machine.txt. A measurement that was already
done is replaced when it is run again; the others stay in results.tsv.

tools.toml lists the measurements, one per tool and mode. These are its fields:
  tool, version, mode  what is timed ("full" is the tool's default run, "graph"
                       is the import graph or the cycle check alone)
  does                 a few words on what the tool does in that run
  languages            the languages of the repositories it runs on
  command              the argv; {repo}, {tools}, {work} and {compare} are filled in
  cwd                  default {work}/out/<tool>, a folder outside the repositories
  env                  extra environment variables
  ok_exit              exit codes that mean the tool finished, default [0]
  clean                paths deleted before every run, so each run is cold
  clean_after          paths deleted once, after the measurement
  files                a regular expression for the number of files the tool read,
                       matched against the output of the trial run (the first
                       group; with no group, the number of matches)
  files_command        an argv whose output the expression is matched against instead
  note                 any setting changed from the defaults, and why

Each measurement starts with one trial run, limited to 600 seconds. It tells
whether the tool finishes and how many runs hyperfine should make. A tool that
fails or passes the limit stays in the results with that status. The
repositories must stay untouched: when git status shows anything after a
measurement, the script stops.
"""
import argparse
import csv
import json
import os
import platform
import re
import shlex
import shutil
import signal
import subprocess
import sys
import tempfile
import time
import tomllib
from datetime import date
from pathlib import Path

LIMIT = 600
LFS_OFF = ["-c", "filter.lfs.smudge=", "-c", "filter.lfs.process=", "-c", "filter.lfs.required=false"]
COLUMNS = ["tool", "version", "mode", "repository", "status", "runs", "median_ms", "mean_ms",
           "stddev_ms", "min_ms", "max_ms", "peak_memory_mb", "files", "note"]
HERE = Path(__file__).resolve().parent


def git(directory, *args):
    return subprocess.run(["git", *LFS_OFF, "-C", directory, *args], check=True, capture_output=True, text=True).stdout.strip()


def fetch(repository, commit, directory):
    # A clone that was interrupted has no HEAD yet, and git fails there: it is fetched again.
    head = subprocess.run(["git", "-C", directory, "rev-parse", "HEAD"], capture_output=True, text=True)
    if head.stdout.strip() == commit:
        return
    directory.mkdir(parents=True, exist_ok=True)
    git(directory, "init", "-q")
    git(directory, "fetch", "-q", "--depth", "1", f"https://github.com/{repository}.git", commit)
    git(directory, "checkout", "-q", "FETCH_HEAD")


def run(argv, cwd, env, limit=LIMIT):
    """Returns the exit code (None past the limit), the output and the seconds."""
    # The output goes to files: a Node program that exits with megabytes still in a pipe loses them.
    with tempfile.TemporaryFile("w+", errors="replace") as out, tempfile.TemporaryFile("w+", errors="replace") as err:
        start = time.perf_counter()
        process = subprocess.Popen(argv, cwd=cwd, env={**os.environ, **env}, stdout=out, stderr=err, start_new_session=True)
        try:
            code = process.wait(timeout=limit)
        except subprocess.TimeoutExpired:
            os.killpg(process.pid, signal.SIGKILL)
            process.wait()
            code = None
        seconds = time.perf_counter() - start
        out.seek(0)
        err.seek(0)
        return code, out.read(), err.read(), seconds


def remove(paths):
    for path in paths:
        shutil.rmtree(path, ignore_errors=True)
        Path(path).unlink(missing_ok=True)


def count_files(pattern, text):
    expression = re.compile(pattern)
    found = expression.findall(text)
    if not found:
        return ""
    return found[0] if expression.groups else len(found)


def runs_for(seconds):
    return (20, 3) if seconds < 2 else (10, 1) if seconds < 30 else (5, 0)


def fill(value, subs):
    if isinstance(value, str):
        for key, text in subs.items():
            value = value.replace("{" + key + "}", text)
    elif isinstance(value, list):
        return [fill(v, subs) for v in value]
    elif isinstance(value, dict):
        return {k: fill(v, subs) for k, v in value.items()}
    return value


def measure(m, repo, work, subs):
    """Returns the result columns of one measurement on one repository."""
    cwd = fill(m.get("cwd", "{work}/out/" + m["tool"]), subs)
    env, command = fill(m.get("env", {}), subs), fill(m["command"], subs)
    clean = fill(m.get("clean", []), subs)
    result = {"status": "ok"}
    Path(work, "out", m["tool"]).mkdir(parents=True, exist_ok=True)
    remove(clean)
    code, out, err, seconds = run(command, cwd, env)
    if code is None:
        result["status"] = "over the limit"
    elif code not in m.get("ok_exit", [0]):
        last = (err.strip().splitlines() or [""])[-1]
        result["status"] = f"failed: exit {code}, {last}"
    else:
        text = out + err
        if "files_command" in m:
            text = "".join(run(fill(m["files_command"], subs), cwd, env)[1:3])
        result["files"] = count_files(m["files"], text) if "files" in m else ""
        runs, warmup = runs_for(seconds)
        report = Path(work, "hyperfine", re.sub(r"\W+", "-", f"{m['tool']}-{m['mode']}-{repo.name}") + ".json")
        argv = ["hyperfine", "-N", "--ignore-failure", "--style", "none", "--runs", str(runs), "--warmup", str(warmup),
                "--export-json", str(report)]
        if clean:
            argv += ["--prepare", "rm -rf " + shlex.join(clean)]
        subprocess.run([*argv, shlex.join(command)], cwd=cwd, env={**os.environ, **env}, check=True, stdout=subprocess.DEVNULL)
        timed = json.loads(report.read_text())["results"][0]
        summary = timed["summary"]
        bad = {run["exit_code"] for run in timed["measurements"]} - set(m.get("ok_exit", [0]))
        if bad:
            result["status"] = f"failed in a timed run: exit {sorted(bad)}"
        wall, memory = summary["time_wall_clock"], summary["memory_peak_resident"]
        result.update(runs=wall["count"], median_ms=wall["median"] * 1000, mean_ms=wall["mean"] * 1000,
                      stddev_ms=wall["stddev"] * 1000, min_ms=wall["min"] * 1000, max_ms=wall["max"] * 1000,
                      peak_memory_mb=memory["max"] / 1e6)
    remove(clean + fill(m.get("clean_after", []), subs))
    if git(repo, "status", "--porcelain", "--ignored"):
        sys.exit(f"{m['tool']} ({m['mode']}) left this in {repo}:\n{git(repo, 'status', '--porcelain', '--ignored')}")
    return result


def describe_machine():
    def output(*argv):
        return subprocess.run(argv, capture_output=True, text=True).stdout.strip()
    if platform.system() == "Darwin":
        cpu, memory = output("sysctl", "-n", "machdep.cpu.brand_string"), f"{int(output('sysctl', '-n', 'hw.memsize')) / 2**30:.0f} GB"
    else:
        cpu = next(line.split(":", 1)[1].strip() for line in open("/proc/cpuinfo") if line.startswith("model name"))
        memory = f"{int(next(line.split()[1] for line in open('/proc/meminfo') if line.startswith('MemTotal'))) / 2**20:.0f} GB"
    return "\n".join([f"date: {date.today()}", f"os: {platform.platform()}", f"processor: {cpu}", f"cores: {os.cpu_count()}",
                      f"memory: {memory}", f"hyperfine: {output('hyperfine', '--version')}", f"node: {output('node', '--version')}",
                      f"python: {platform.python_version()}", f"cargo: {output('cargo', '--version')}"]) + "\n"


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("binary", type=Path)
    parser.add_argument("tools", type=Path)
    parser.add_argument("work", type=Path)
    parser.add_argument("--only", action="append", default=[])
    parser.add_argument("--tool", action="append", default=[])
    args = parser.parse_args()
    binary, tools, work = args.binary.resolve(), args.tools.resolve(), args.work.resolve()
    with open(HERE.parent / "budgets.tsv", newline="") as file:
        targets = [t for t in csv.DictReader(file, delimiter="\t") if not args.only or t["repository"].split("/")[1] in args.only]
    with open(HERE / "tools.toml", "rb") as file:
        measurements = tomllib.load(file)["measurement"]
    version = subprocess.run([binary, "--version"], check=True, capture_output=True, text=True).stdout.split()[-1]
    # ascore leaves test files out by default and most of the others read them, so it is timed both ways.
    for mode, flags in (("full, with tests", ["--include-tests"]), ("full", [])):
        measurements.insert(0, {"tool": "ascore", "version": version, "mode": mode, "does": "import graph, cycles, score",
                                "languages": ["typescript", "python", "rust", "go"], "command": [str(binary), "{repo}", *flags],
                                "files_command": [str(binary), "{repo}", "--json", *flags],
                                "files": r'"counts":\s*\{\s*"files":\s*(\d+)'})
    work.mkdir(parents=True, exist_ok=True)
    (work / "machine.txt").write_text(describe_machine())
    (work / "hyperfine").mkdir(exist_ok=True)
    results_file = work / "results.tsv"
    rows = {}
    if results_file.exists():
        with open(results_file, newline="") as file:
            rows = {(r["tool"], r["mode"], r["repository"]): r for r in csv.DictReader(file, delimiter="\t")}
    for target in targets:
        name = target["repository"].split("/")[1]
        repo = work / "repos" / name
        if any(m["tool"] in args.tool or not args.tool for m in measurements if target["language"] in m["languages"]):
            fetch(target["repository"], target["commit"], repo)
        for m in measurements:
            if target["language"] not in m["languages"] or (args.tool and m["tool"] not in args.tool):
                continue
            result = measure(m, repo, work, {"repo": str(repo), "tools": str(tools), "work": str(work), "compare": str(HERE)})
            rows[(m["tool"], m["mode"], name)] = {"tool": m["tool"], "version": m["version"], "mode": m["mode"], "repository": name,
                                                   "note": m.get("note", ""), **{k: f"{v:.1f}" if isinstance(v, float) else v for k, v in result.items()}}
            with open(results_file, "w", newline="") as file:
                writer = csv.DictWriter(file, COLUMNS, delimiter="\t", restval="")
                writer.writeheader()
                writer.writerows(rows.values())
            r = rows[(m["tool"], m["mode"], name)]
            print(f"{m['tool']} ({m['mode']}) on {name}: {r['status']}, median {r.get('median_ms', '-')} ms, "
                  f"{r.get('runs', '-')} runs, {r.get('peak_memory_mb', '-')} MB, {r.get('files', '-')} files", flush=True)


main()
