#!/usr/bin/env python3
"""Prints the candidates R, L and P of a Go tree, as ../protocol-isolation.md defines them.

Usage: isolation.py DIRECTORY [--packages]   (--packages adds the lines and the needed libraries of every package)"""
import json, math, os, sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "excess"))
from excess import closure
from footprint import GENERATED, go_mod, imports, read, skipped, starts

CANDIDATES = {"R": lambda n: 1 / (1 + n), "L": lambda n: 1 / (1 + math.log2(1 + n)), "P": lambda n: float(n == 0)}


def library(name, required):
    first = "/".join(name.split("/")[:3])
    if name.split("/")[0] in ("github.com", "gitlab.com", "bitbucket.org"):
        return first
    return max((m for m in required if starts(m, name)), key=len, default=first)


def isolation(root, packages=False):
    modules, files, go_files = {}, [], 0
    for top, dirs, names in os.walk(root):
        dirs[:] = [name for name in dirs if not skipped(name)]
        directory = os.path.relpath(top, root)
        for name in sorted(names):
            path = os.path.join(top, name)
            go_files += name.endswith(".go") and not name.endswith("_test.go") and not skipped(name)
            if os.path.islink(path):
                continue
            if name == "go.mod":
                modules[directory] = go_mod(read(path))
            elif name.endswith(".go") and not skipped(name) and not GENERATED.search(name):
                files.append((directory, path))
    home, lines, wanted = {}, {}, []
    for directory, path in files:
        module = directory
        while module not in modules and module != ".":
            module = os.path.dirname(module) or "."
        if module not in modules:
            continue
        text = read(path)
        home[directory] = module
        lines[directory] = lines.get(directory, 0) + text.count("\n") + (text[-1:] not in ("", "\n"))
        wanted += [(directory, name) for name in imports(text)]
    direct, uses = {d: set() for d in home}, {d: set() for d in home}
    for directory, name in wanted:
        module = home[directory]
        owners = [m for m in sorted(modules) if modules[m][0] and starts(modules[m][0], name)]
        if owners:
            # The longest module path wins. Of modules with the same path, the importing one wins, then the first.
            owner = max(owners, key=lambda m: (len(modules[m][0]), m == module))
            target = os.path.normpath(os.path.join(owner, name[len(modules[owner][0]):].strip("/")))
            if home.get(target) == owner:
                uses[directory].add(target)
        elif "." in name.split("/")[0]:
            direct[directory].add(library(name, modules[module][1]))
    needed = closure(direct, uses)
    total = sum(lines.values())

    def mean(g):
        return sum(lines[d] * g(len(needed[d])) for d in home) / total if total else None

    report = {name: mean(g) for name, g in CANDIDATES.items()}
    report.update({"lines": total, "packages": len(home), "libraries": len(set().union(*direct.values())),
                   "needed_mean": mean(lambda n: n), "go_files": go_files})
    if packages:
        report["per_package"] = {d: {"lines": lines[d], "imports": sorted(direct[d]), "uses": sorted(uses[d]),
                                     "needed": sorted(needed[d])} for d in sorted(home)}
    return report


if __name__ == "__main__":
    print(json.dumps(isolation(sys.argv[1], "--packages" in sys.argv), indent=1))
