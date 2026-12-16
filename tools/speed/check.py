#!/usr/bin/env python3
"""Fails when ascore is slower than the budget of a language.

Usage: check.py <ascore binary>

budgets.tsv names one well-known repository per language, pinned to a commit,
and the milliseconds a scan of it may take on a GitHub runner. The best of
five runs counts. A budget is about three times the time measured on the
runner, because the same run varies there by about half. So the check catches
a threefold slowdown, and the printed phase times show the smaller drifts.
A scan that finds fewer files than min_files fails too: it is fast because it
is broken.
"""
import csv
import json
import subprocess
import sys
import tempfile
import time
from pathlib import Path

RUNS = 5


def clone(repository, commit, directory):
    for args in (["init", "-q"],
                 ["fetch", "-q", "--depth", "1", f"https://github.com/{repository}.git", commit],
                 ["checkout", "-q", "FETCH_HEAD"]):
        subprocess.run(["git", "-C", directory, *args], check=True)


def main():
    binary = Path(sys.argv[1]).resolve()
    slow = []
    with open(Path(__file__).with_name("budgets.tsv"), newline="") as file:
        targets = list(csv.DictReader(file, delimiter="\t"))
    for target in targets:
        with tempfile.TemporaryDirectory() as directory:
            clone(target["repository"], target["commit"], directory)
            times = []
            for _ in range(RUNS):
                start = time.perf_counter()
                run = subprocess.run([binary, directory, "--json", "--timing"], check=True, capture_output=True, text=True)
                times.append((time.perf_counter() - start) * 1000)
                print(f"{times[-1]:6.0f} ms  {run.stderr.strip().removeprefix(directory + ': ')}")
        files = json.loads(run.stdout)["counts"]["files"]
        if files < int(target["min_files"]):
            sys.exit(f"{target['repository']}: only {files} files scanned, expected {target['min_files']}")
        best, budget = min(times), float(target["budget_ms"])
        verdict = "ok" if best <= budget else "TOO SLOW"
        print(f"{target['language']}, {target['repository']}: best {best:.0f} ms, budget {budget:.0f} ms: {verdict}", flush=True)
        if best > budget:
            slow.append(target["language"])
    sys.exit(f"over the budget: {', '.join(slow)}" if slow else 0)


main()
