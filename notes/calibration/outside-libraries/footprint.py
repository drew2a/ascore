#!/usr/bin/env python3
"""Prints the footprint of outside libraries of a Go tree, as protocol.md defines it.

Usage: footprint.py DIRECTORY"""
import json, os, re, sys

GENERATED = re.compile(r"(_test|\.pb|_gen|\.gen|_generated)\.go$|^zz_generated.*\.go$")
TOKEN = re.compile(r'//[^\n]*|/\*.*?\*/|"[^"\n]*"|`[^`]*`|\w+|[^\s\w]', re.S)


def skipped(name):
    return name in ("vendor", "testdata") or name.startswith(("_", "."))


def read(path):
    with open(path, encoding="utf-8-sig", errors="replace") as file:
        return file.read()


def imports(text):
    """The import declarations stand between the package clause and the first other declaration."""
    tokens = (t for t in (m.group() for m in TOKEN.finditer(text)) if t != ";" and not t.startswith(("//", "/*")))
    next(tokens, None), next(tokens, None)  # package NAME
    while next(tokens, None) == "import":
        group = False
        for token in tokens:
            if token == "(":
                group = True
            elif token == ")":
                break
            elif token[0] in "\"`":
                yield token[1:-1]
                if not group:
                    break
            # Anything else is an alias, a dot or a blank.


def go_mod(text):
    module, required, block = None, [], None
    for line in text.splitlines():
        words = line.split("//")[0].replace("(", " ( ").replace('"', " ").split()
        if not words:
            continue
        if block:
            if words[0] == ")":
                block = None
                continue
            words = [block, *words]
        elif len(words) > 1 and words[1] == "(":
            block = words[0]
            continue
        if words[0] == "module" and len(words) > 1:
            module = words[1]
        if words[0] == "require" and len(words) > 1:
            required.append(words[1])
    return module, required


def starts(module, path):
    return path == module or path.startswith(module + "/")


def footprint(root):
    modules, files = {}, []
    for top, dirs, names in os.walk(root):
        dirs[:] = [name for name in dirs if not skipped(name)]
        directory = os.path.relpath(top, root)
        for name in names:
            path = os.path.join(top, name)
            if os.path.islink(path):
                continue
            if name == "go.mod":
                modules[directory] = go_mod(read(path))
            elif name.endswith(".go") and not skipped(name) and not GENERATED.search(name):
                files.append((directory, path))
    own = [module for module, _ in modules.values() if module]
    count, libraries = dict.fromkeys(modules, 0), {directory: set() for directory in modules}
    for directory, path in files:
        while directory not in modules and directory not in ("", "."):
            directory = os.path.dirname(directory) or "."
        if directory not in modules:
            continue
        count[directory] += 1
        for name in imports(read(path)):
            if "." not in name.split("/")[0] or any(starts(module, name) for module in own):
                continue
            required = [module for module in modules[directory][1] if starts(module, name)]
            libraries[directory].add(max(required, key=len) if required else "/".join(name.split("/")[:3]))
    total = sum(count.values())
    return {
        "footprint": sum(count[d] * len(libraries[d]) for d in modules) / total if total else None,
        "modules": len(modules),
        "files": total,
        "libraries": len(set().union(*libraries.values())),
        "per_module": [{"directory": d, "files": count[d], "libraries": sorted(libraries[d])} for d in sorted(modules)],
    }


if __name__ == "__main__":
    print(json.dumps(footprint(sys.argv[1]), indent=1))
