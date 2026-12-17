#!/usr/bin/env python3
"""Checks results.csv against the three conditions of protocol.md."""
import csv, os, statistics as st

rows = list(csv.DictReader(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "results.csv"))))
signs = lambda v: f"up {sum(x > 0 for x in v)}, same {sum(x == 0 for x in v)}, down {sum(x < 0 for x in v)} of {len(v)}"


def report(label, of):
    scored = [int(r["score_after"]) - int(r["score_before"]) for r in of if r["score_before"] and r["score_after"]]
    print(f"{label}: {len(of)} pull requests, {len({r['repository'] for r in of})} repositories")
    if not scored:
        return
    print(f"  score: {signs(scored)}, median {st.median(scored):+}, mean {st.mean(scored):+.0f}, range {min(scored)} to {max(scored)}")
    for m in "acyclicity modularity coupling fan_out main_sequence".split():
        print(f"  {m}: {signs([float(r[m + '_delta']) for r in of if r[m + '_delta']])}")
    for m in "cycles", "files_in_cycles":
        print(f"  {m}: {signs([int(r[m + '_after']) - int(r[m + '_before']) for r in of])}")


report("A", [r for r in rows if r["set"] == "A"])
report("C", [r for r in rows if r["set"] == "C"])
report("C without code changes", [r for r in rows if r["set"] == "C" and r["changes_code"] == "0"])
report("C with code changes", [r for r in rows if r["set"] == "C" and r["changes_code"] == "1"])
