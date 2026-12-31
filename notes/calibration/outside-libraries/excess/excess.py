#!/usr/bin/env python3
"""Prints the candidates M1 to M4 of a Go tree, as ../protocol-excess.md defines them.

Usage: excess.py DIRECTORY [--packages]   (--packages adds what every package imports and every module carries)"""
import json, math, os, sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from footprint import GENERATED, TOKEN, go_mod, imports, read, skipped, starts


def package_name(text):
    tokens = [m.group() for m in TOKEN.finditer(text) if not m.group().startswith(("//", "/*"))]
    return tokens[1] if len(tokens) > 1 else None


def closure(own, edges):
    """What each key has of its own and through the edges, followed to the end."""
    result, moved = {key: set(value) for key, value in own.items()}, True
    while moved:
        moved = False
        for key, targets in edges.items():
            size = len(result[key])
            result[key].update(*(result[target] for target in targets))
            moved |= len(result[key]) > size
    return result


def excess(root, packages=False):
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
    home, names, wanted = {}, {}, []
    for directory, path in files:
        module = directory
        while module not in modules and module != ".":
            module = os.path.dirname(module) or "."
        if module not in modules:
            continue
        text = read(path)
        home[directory] = module
        names.setdefault(directory, set()).add(package_name(text))
        wanted += [(directory, name) for name in imports(text)]
    direct, uses = {d: set() for d in home}, {d: set() for d in home}
    module_uses = {m: set() for m in modules}
    for directory, name in wanted:
        module = home[directory]
        owners = [m for m in sorted(modules) if modules[m][0] and starts(modules[m][0], name)]
        if owners:
            # The longest module path wins. Of modules with the same path, the importing one wins, then the first.
            owner = max(owners, key=lambda m: (len(modules[m][0]), m == module))
            target = os.path.normpath(os.path.join(owner, name[len(modules[owner][0]):].strip("/")))
            module_uses[module].add(owner)
            if home.get(target) == owner:
                uses[directory].add(target)
        elif "." in name.split("/")[0]:
            required = [m for m in modules[module][1] if starts(m, name)]
            direct[directory].add(max(required, key=len) if required else "/".join(name.split("/")[:3]))
    needed = closure(direct, uses)
    pooled = {m: set() for m in modules}
    for directory in home:
        pooled[home[directory]] |= needed[directory]
    carried = closure(pooled, module_uses)

    def import_path(directory):
        rest = os.path.relpath(directory, home[directory])
        return (modules[home[directory]][0] or "") + ("" if rest == "." else "/" + rest)

    public = [d for d in sorted(home) if names[d] != {"main"} and "internal" not in import_path(d).split("/")]
    pairs = [(len(needed[d]), len(carried[home[d]])) for d in public]
    n, c, count = sum(p[0] for p in pairs), sum(p[1] for p in pairs), len(public)
    libraries = len(set().union(*direct.values()))
    measured = c > 0
    report = {
        "measured": measured,
        "M1": n / c if measured else None,
        "M2": sum(a / b if b else 1 for a, b in pairs) / count if measured else None,
        "M3": 1 - math.sqrt((c - n) / (count * libraries)) if measured else None,
        "M4": 1 / (1 + (c - n) / count) if measured else None,
        "public": count, "needed": n, "carried": c, "excess": c - n,
        "libraries": libraries, "modules": len(modules), "packages": len(home), "go_files": go_files,
    }
    if packages:
        report["per_package"] = {d: {
            "path": import_path(d), "module": home[d], "public": d in public, "main": names[d] == {"main"},
            "imports": sorted(direct[d]), "uses": sorted(uses[d]), "needed": len(needed[d])} for d in sorted(home)}
        report["per_module"] = {m: {"path": modules[m][0], "carried": sorted(carried[m])} for m in sorted(modules)}
    return report


if __name__ == "__main__":
    print(json.dumps(excess(sys.argv[1], "--packages" in sys.argv), indent=1))
