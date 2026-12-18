#!/usr/bin/env python3
"""Compare the Go package edges ascore reads with those of `go list`.

usage: compare.py ASCORE_BINARY CLONE MISSING_OUT EXTRA_OUT

The node is the package: the reference has an edge from the directory of a
package to the directory of each package it imports, ascore has one between
two nodes named "<directory>/*.go". MISSING_OUT gets the edges the reference
has and ascore lacks, EXTRA_OUT the edges ascore has and the reference lacks,
one "from -> to" per line. A sample of 30 extra edges is classified:
a = the import stands only in files the Go tool ignores on this platform,
b = another reason that the script names, c = unexplained (a mistake of
ascore until shown otherwise).
Standard library only. The only Go commands run are `go list` and
`go run fileimports.go`.
"""
import json
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ENV = dict(os.environ, GOTOOLCHAIN="local")
SAMPLE = 30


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


def file_imports(clone, files):
    imports_of = {}
    run = subprocess.run(["go", "run", "fileimports.go"], cwd=HERE, env=ENV, text=True, capture_output=True,
                         input="".join(os.path.join(clone, f) + "\n" for f in files))
    if run.returncode != 0:
        sys.exit("fileimports.go failed: " + run.stderr)
    for line in run.stdout.splitlines():
        found = json.loads(line)
        imports_of[os.path.relpath(found["file"], clone)] = found["imports"]
    return imports_of


def only_constrained_files(clone, directory):
    """True when every non-test Go file of the directory has a //go:build line."""
    names = [n for n in os.listdir(os.path.join(clone, directory))
             if n.endswith(".go") and not n.endswith("_test.go")]
    for name in names:
        with open(os.path.join(clone, directory, name), errors="replace") as source:
            head = []
            for line in source:
                if line.startswith("package "):
                    break
                head.append(line)
        if not any(line.startswith("//go:build") for line in head):
            return False
    return bool(names)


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
    packages = [p for p in packages if "Dir" in p]

    def directory(package):
        return os.path.relpath(real(package["Dir"]), clone)

    by_import_path = {}
    by_directory = {}
    for package in packages:
        by_import_path.setdefault(package["ImportPath"], package)
        by_directory.setdefault(directory(package), package)

    def has_code(package):
        return bool(package.get("GoFiles") or package.get("CgoFiles"))

    reference_dirs = {directory(p) for p in packages if has_code(p) and not directory(p).startswith("..")}
    reference = set()
    for package in packages:
        source = directory(package)
        if source not in reference_dirs:
            continue
        import_map = package.get("ImportMap", {})
        for path in package.get("Imports", []):
            target = by_import_path.get(import_map.get(path, path))
            if target is None:
                continue
            to = directory(target)
            if to in reference_dirs and to != source:
                reference.add((source, to))

    run = subprocess.run([binary, "--edges", clone], capture_output=True, text=True)
    if run.returncode != 0:
        sys.exit("ascore failed: " + run.stderr)
    graph = json.loads(run.stdout)
    nodes = graph["files"]

    def package_directory(node):
        if node == "*.go":
            return "."
        if node.endswith("/*.go"):
            return node[:-len("/*.go")]
        return None

    ascore_dirs = {package_directory(n) for n in nodes} - {None}
    single_files = sum(1 for n in nodes if n.endswith(".go") and package_directory(n) is None)
    ascore_edges = set()
    for a, b in graph["edges"]:
        da, db = package_directory(nodes[a]), package_directory(nodes[b])
        if da is not None and db is not None:
            ascore_edges.add((da, db))

    comparable = {e for e in reference if e[0] in ascore_dirs and e[1] in ascore_dirs}
    missing = sorted(comparable - ascore_edges)
    extra = sorted(ascore_edges - reference)
    found = len(comparable) - len(missing)
    percent = 100 * found / len(comparable) if comparable else 100.0

    step = max(1, len(extra) / SAMPLE)
    sample = [extra[int(i * step)] for i in range(min(SAMPLE, len(extra)))]
    ignored_files = sorted({os.path.join(a, f) if a != "." else f
                            for a, _ in sample if a in by_directory
                            for f in by_directory[a].get("IgnoredGoFiles", [])})
    ignored_imports = file_imports(clone, ignored_files) if ignored_files else {}
    classes = {"a": 0, "b": 0, "c": 0}
    examples = {}
    for a, b in sample:
        source, target = by_directory.get(a), by_directory.get(b)
        reason = None
        if source is None and only_constrained_files(clone, a):
            klass, reason = "a", "importing package not listed, all its files have a build constraint"
        elif target is None and only_constrained_files(clone, b):
            klass, reason = "a", "target package not listed, all its files have a build constraint"
        elif source is None or target is None:
            klass, reason = "b", "directory is in no listed module"
        elif not has_code(source):
            klass, reason = "a", "importing package has only ignored files"
        elif not has_code(target):
            klass, reason = "a", "target package has only ignored files"
        else:
            klass = "c"
            for f in source.get("IgnoredGoFiles", []):
                name = os.path.join(a, f) if a != "." else f
                for path in ignored_imports.get(name, []):
                    imported = by_import_path.get(path)
                    if imported is not None and directory(imported) == b:
                        klass, reason = "a", "import in an ignored file"
        classes[klass] += 1
        if klass != "a":
            examples.setdefault((klass, reason), (a, b))

    with open(missing_out, "w") as out:
        out.writelines(f"{a} -> {b}\n" for a, b in missing)
    with open(extra_out, "w") as out:
        out.writelines(f"{a} -> {b}\n" for a, b in extra)
    print(f"modules skipped: {skipped}")
    print(f"packages in ascore: {len(ascore_dirs)}")
    print(f"packages in the reference: {len(reference_dirs)}")
    print(f"reference edges between packages ascore has: {len(comparable)}")
    print(f"found by ascore: {found} ({percent:.2f}%)")
    print(f"edges ascore has that the reference lacks: {len(extra)}")
    print(f"sample of {len(sample)}: a={classes['a']} b={classes['b']} c={classes['c']}")
    for (klass, reason), (a, b) in examples.items():
        print(f"  {klass} {reason}: {a} -> {b}")
    print(f"single-file nodes: {single_files}")


if __name__ == "__main__":
    main()
