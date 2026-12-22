"""Measures every tree of trees.tsv again and writes one JSON file for each.

Run: python3 measure.py <path to ascore> <folder for the results>

For each row it downloads the repository at that commit from GitHub, runs
ascore on it and looks for a file of instructions for a coding agent. The
pilot was measured this way with ascore 0.7.0.
"""
import concurrent.futures
import csv
import json
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

# A file or folder with one of these names, at any depth and in any case,
# counts as instructions for an agent. node_modules is not searched.
AGENT_FILES = {
    "claude.md", "agents.md", "gemini.md", ".cursorrules", ".cursor", ".claude",
    "copilot-instructions.md", ".windsurfrules", ".clinerules",
}

ascore, results = sys.argv[1], Path(sys.argv[2])
results.mkdir(parents=True, exist_ok=True)


def measure(row):
    repo, date, commit = row["repository"], row["date"], row["commit"]
    out = results / f"{repo.replace('/', '__')}@{date}.json"
    if out.exists():
        return f"{repo} {date} already measured"
    work = Path(tempfile.mkdtemp())
    try:
        tree = work / "tree"
        tree.mkdir()
        archive = work / "tree.tgz"
        url = f"https://codeload.github.com/{repo}/tar.gz/{commit}"
        for _ in range(3):
            got = subprocess.run(["curl", "-sfL", "--max-time", "600", "-o", archive, url])
            if got.returncode == 0:
                break
        else:
            return f"{repo} {date} not downloaded"
        subprocess.run(["tar", "-xzf", archive, "-C", tree, "--strip-components", "1"],
                       capture_output=True)
        run = subprocess.run([ascore, tree, "--json"], capture_output=True, timeout=300)
        if run.returncode:
            return f"{repo} {date} ascore failed: {run.stderr.decode()[:100]}"
        found = []
        for folder, folders, files in os.walk(tree):
            if "node_modules" in folders:
                folders.remove("node_modules")
            found += [os.path.relpath(os.path.join(folder, name), tree)
                      for name in folders + files if name.lower() in AGENT_FILES]
        report = json.loads(run.stdout)
        out.write_text(json.dumps({"repository": repo, "date": date, "commit": commit,
                                   "agent_files": found[:50], "report": report}))
        return f"{repo} {date} measured, score {report['score']}"
    except Exception as error:
        return f"{repo} {date} failed: {str(error)[:120]}"
    finally:
        shutil.rmtree(work, ignore_errors=True)


with open(Path(__file__).parent / "trees.tsv") as f:
    rows = list(csv.DictReader(f, delimiter="\t"))
with concurrent.futures.ThreadPoolExecutor(6) as pool:
    for line in pool.map(measure, rows):
        print(line, flush=True)
