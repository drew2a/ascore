#!/usr/bin/env python3
"""Writes the pull requests and the reference cases of the earlier studies, with their commits, as lists for measure.py.

Usage: old_lists.py   (writes typescript.tsv, python.tsv, rust.tsv and reference.tsv into old/ next to this script)"""
import csv, json, os

HERE = os.path.dirname(os.path.abspath(__file__))
SOURCES = {
    "typescript": ("pull-requests/results-score-version-4.csv", "repo", "pr"),
    "python": ("python/results.csv", "repo", "pr"),
    "rust": ("rust/results.csv", "repository", "number"),
}

os.makedirs(f"{HERE}/old", exist_ok=True)
for language, (path, repository, number) in SOURCES.items():
    with open(f"{HERE}/../{path}", newline="") as source, open(f"{HERE}/old/{language}.tsv", "w") as target:
        for row in csv.DictReader(source):
            if row["set"] in ("A", "C"):
                title = " ".join(row["title"].split())
                target.write("\t".join([row["set"], language, row[repository], row[number], title, row["before_sha"], row["after_sha"]]) + "\n")

with open(f"{HERE}/../known-cleanups/cases.json") as source, open(f"{HERE}/old/reference.tsv", "w") as target:
    for case in json.load(source):
        target.write("\t".join(["K", "typescript", case["repo"], case["id"], case["repo"], case["before"], case["after"]]) + "\n")
