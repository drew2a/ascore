#!/usr/bin/env python3
"""Compare the Go import edges ascore reads with those of `go list`.

usage: compare.py ASCORE_BINARY CLONE MISSING_OUT EXTRA_OUT

MISSING_OUT gets the edges the reference has and ascore lacks, EXTRA_OUT the
edges ascore has and the reference lacks, one "from -> to" per line.
Standard library only. The only Go commands run are `go list` and
`go run fileimports.go`.
"""
import json
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ENV = dict(os.environ, GOTOOLCHAIN="local")


def find_modules(clone):
    found = []
    for top, dirs, files in os.walk(clone):
        dirs[:] = [d for d in dirs if d not in ("vendor", "testdata", ".git")]
        if "go.mod" in files:
            found.append(top)
    return sorted(found)


def decode_stream(text):
    decoder = json.JSONDecoder()
    at = 0
    while True:
        while at < len(text) and text[at].isspace():
            at += 1
        if at >= len(text):
            return
        value, at = decoder.raw_decode(text, at)
        yield value


def go_list(module):
    run = subprocess.run(["go", "list", "-e", "-json", "./..."], cwd=module, env=ENV,
                         capture_output=True, text=True)
    packages = list(decode_stream(run.stdout))
    if run.returncode != 0 and not packages:
        sys.stderr.write(f"skipped {module}: {run.stderr.strip()[:300]}\n")
        return None
    return packages


def real(path):
    return os.path.realpath(path)


def main():
    binary, clone, missing_out, extra_out = sys.argv[1:5]
    clone = real(clone)
    skipped = 0
    packages = []
    for module in find_modules(clone):
        listed = go_list(module)
        if listed is None:
            skipped += 1
        else:
            packages += listed
    by_import_path = {}
    for package in packages:
        by_import_path.setdefault(package["ImportPath"], package)

    def files_of(package):
        names = package.get("GoFiles", []) + package.get("CgoFiles", [])
        return [os.path.relpath(os.path.join(real(package["Dir"]), name), clone) for name in names]

    reference_files = {f for package in packages if "Dir" in package for f in files_of(package)}
    reference_files = {f for f in reference_files if not f.startswith("..")}

    imports_of = {}
    run = subprocess.run(["go", "run", "fileimports.go"], cwd=HERE, env=ENV, text=True, capture_output=True,
                         input="\n".join(os.path.join(clone, f) for f in sorted(reference_files)) + "\n")
    if run.returncode != 0:
        sys.exit("fileimports.go failed: " + run.stderr)
    for line in run.stdout.splitlines():
        found = json.loads(line)
        imports_of[os.path.relpath(found["file"], clone)] = found["imports"]

    reference = set()
    for package in packages:
        if "Dir" not in package:
            continue
        import_map = package.get("ImportMap", {})
        for source in files_of(package):
            for path in imports_of.get(source, []):
                target = by_import_path.get(import_map.get(path, path))
                if target is None or "Dir" not in target:
                    continue
                for to in files_of(target):
                    if not to.startswith("..") and to != source:
                        reference.add((source, to))

    run = subprocess.run([binary, "--edges", clone], capture_output=True, text=True)
    if run.returncode != 0:
        sys.exit("ascore failed: " + run.stderr)
    graph = json.loads(run.stdout)
    scanned = [f for f in graph["files"] if f.endswith(".go")]
    scanned_set = set(scanned)
    paths = graph["files"]
    ascore_edges = {(paths[a], paths[b]) for a, b in graph["edges"]}
    ascore_edges = {e for e in ascore_edges if e[0] in scanned_set and e[1] in scanned_set}

    comparable = {e for e in reference if e[0] in scanned_set and e[1] in scanned_set}
    missing = sorted(comparable - ascore_edges)
    extra = sorted(ascore_edges - reference)
    found = len(comparable) - len(missing)
    percent = 100 * found / len(comparable) if comparable else 100.0

    with open(missing_out, "w") as out:
        out.writelines(f"{a} -> {b}\n" for a, b in missing)
    with open(extra_out, "w") as out:
        out.writelines(f"{a} -> {b}\n" for a, b in extra)
    print(f"modules skipped: {skipped}")
    print(f"files scanned by ascore: {len(scanned)}")
    print(f"files in the reference: {len(reference_files)}")
    print(f"reference edges between scanned files: {len(comparable)}")
    print(f"found by ascore: {found} ({percent:.2f}%)")
    print(f"edges ascore has that the reference lacks: {len(extra)}")


if __name__ == "__main__":
    main()
