#!/usr/bin/env python3
"""Builds small Go trees, applies the change that each property names, and prints what M1 to M4 do.

Usage: properties.py

A tree is a dictionary. A key is a package directory, a value is (package name, imports). "mod" lists the directories
with a go.mod. An import of "h.com/x/y" is an outside library; an import that starts with "own.com/r" is of the tree."""
import os, sys, tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from excess import excess

OWN = "own.com/r"
FORMULAS = ("M1", "M2", "M3", "M4")


def lib(name):
    return f"{name}.com/x/y"


def measure(tree, mod=(".",)):
    with tempfile.TemporaryDirectory() as root:
        for directory in mod:
            os.makedirs(os.path.join(root, directory), exist_ok=True)
            with open(os.path.join(root, directory, "go.mod"), "w") as file:
                file.write(f"module {OWN if directory == '.' else OWN + '/' + directory}\n")
        for directory, (name, wanted) in tree.items():
            os.makedirs(os.path.join(root, directory), exist_ok=True)
            with open(os.path.join(root, directory, "a.go"), "w") as file:
                file.write(f"package {name}\n" + "".join(f'import "{path}"\n' for path in wanted))
        return excess(root)


def own(directory):
    return f"{OWN}/{directory}"


def many(count, libraries_of):
    return {f"p{i}": ("p", [lib(name) for name in libraries_of(i)]) for i in range(count)}


ROOT, SPLIT = (".",), (".", "b")
heavy = [lib(f"k{i}") for i in range(9)]
shared = {"a": ("a", [lib("c"), lib("h")]), "b": ("b", [lib("c")])}
one = {"a": ("a", [lib("c")]), "b": ("b", [lib("h")])}
program = {"a": ("a", [lib("c")]), "b": ("main", [lib("h")])}
idle = {"a": ("a", []), "b": ("b", [lib("h")])}
clean_program = {"a": ("a", []), "b": ("main", [lib("h")])}
everyone = many(300, lambda i: ["c"])
wide = many(300, lambda i: [f"l{i % 30}"])
light_and_heavy = {**{f"p{i}": ("p", [lib("c")]) for i in range(299)},
                   "s/q": ("q", [lib("c"), *(lib(f"k{i}") for i in range(50))])}


def plus(tree, directory, *wanted):
    name, old = tree[directory]
    return {**tree, directory: (name, [*old, *wanted])}


def minus(tree, library):
    return {d: (name, [path for path in wanted if path != lib(library)]) for d, (name, wanted) in tree.items()}


# property, case, tree and modules before, tree and modules after, what is asked of the change
CASES = [
    (1, "a library needed by one of two packages leaves", (shared, ROOT), (minus(shared, "h"), ROOT), "not down"),
    (1, "a library needed by every package leaves", (shared, ROOT), (minus(shared, "c"), ROOT), "not down"),
    (1, "the last library of the tree leaves", (idle, ROOT), (minus(idle, "h"), ROOT), "not down"),
    (2, "a new library in one of two packages", (one, ROOT), (plus(one, "a", lib("n")), ROOT), "not up"),
    (2, "a new library in the package that all others import",
     ({**one, "base": ("base", []), "a": ("a", [lib("c"), own("base")]), "b": ("b", [lib("h"), own("base")])}, ROOT),
     ({**one, "base": ("base", [lib("n")]), "a": ("a", [lib("c"), own("base")]), "b": ("b", [lib("h"), own("base")])}, ROOT),
     "not up"),
    (2, "a new library in a module of one package that carries nothing else",
     ({"a": ("a", [lib("c"), lib("h")]), "c": ("c", [lib("c")]), "b": ("b", [])}, SPLIT),
     ({"a": ("a", [lib("c"), lib("h")]), "c": ("c", [lib("c")]), "b": ("b", [lib("n")])}, SPLIT), "not up"),
    (2, "a new library in a package main", (program, ROOT), (plus(program, "b", lib("n")), ROOT), "not up"),
    (3, "one of two packages gets its own module", (one, ROOT), (one, SPLIT), "up"),
    (3, "the package that stays carries nothing after the split", (idle, ROOT), (idle, SPLIT), "up"),
    (3, "the package that needs the library is a program, and the one that stays needs another library",
     (program, ROOT), (program, SPLIT), "up"),
    (3, "the package that needs the library is a program, and the one that stays needs nothing",
     (clean_program, ROOT), (clean_program, SPLIT), "up"),
    (3, "the moved package still imports the main module",
     (plus(one, "b", own("a")), ROOT), (plus(one, "b", own("a")), SPLIT), "up"),
    (3, "packages that need the library come from two modules, and one of them brings a heavy module along",
     ({"a": ("a", [lib("c")]), "q": ("q", [lib("h")]), "w": ("w", [lib("h"), own("z")]), "z": ("z", heavy)},
      (".", "w", "z")),
     ({"a": ("a", [lib("c")]), "b/q": ("q", [lib("h")]), "b/w": ("w", [lib("h"), own("z")]), "z": ("z", heavy)},
      (".", "b", "z")), "up"),
    (4, "a program that needs what the others need gets its own module",
     ({**one, "e": ("main", [lib("c")])}, ROOT), ({**one, "e": ("main", [lib("c")])}, (".", "e")), "same"),
    (5, "a new program with a library of its own, in a new module",
     (one, ROOT), ({**one, "e": ("main", [lib("n")])}, (".", "e")), "same"),
    (5, "the same beside a tree with no excess",
     ({"a": ("a", [lib("c")])}, ROOT), ({"a": ("a", [lib("c")]), "e": ("main", [lib("n")])}, (".", "e")), "same"),
    (6, "300 packages that need one library each, 30 in all; one gets a new library",
     (wide, ROOT), (plus(wide, "p0", lib("n")), ROOT), "0.01"),
    (6, "300 packages that all need one library; one gets a new library",
     (everyone, ROOT), (plus(everyone, "p0", lib("n")), ROOT), "0.01"),
    (6, "299 light packages and a module with 50 more libraries; one light package imports it",
     (light_and_heavy, (".", "s")), (plus(light_and_heavy, "p0", own("s/q")), (".", "s")), "0.01"),
    (6, "300 packages, 10 libraries, all needed only by p0; p1 to p299 import p1, and p1 begins to import p0",
     (chain := {"p0": ("p", [lib(f"l{i}") for i in range(10)]), "p1": ("p", []),
                **{f"p{i}": ("p", [own("p1")]) for i in range(2, 300)}}, ROOT),
     (plus(chain, "p1", own("p0")), ROOT), "0.01"),
    # Not one of the six properties: changes after which nobody carries less.
    (0, "a package begins to import another one of its module that it did not need",
     (one, ROOT), (plus(one, "a", own("b")), ROOT), "not up"),
    (0, "a public package that carries too much is renamed to internal",
     ({**one, "c": ("c", [])}, ROOT), ({**one, "internal/c": ("c", [])}, ROOT), "not up"),
    (0, "a public package with no imports is added in a new module",
     (one, ROOT), ({**one, "n": ("n", [])}, (".", "n")), "not up"),
]


def verdict(asked, before, after):
    if before is None or after is None:
        return "no value"
    change = after - before
    return "holds" if {"not down": change > -1e-12, "not up": change < 1e-12, "up": change > 1e-12,
                       "same": abs(change) < 1e-12, "0.01": abs(change) <= 0.01}[asked] else "BREAKS"


if __name__ == "__main__":
    for number, case, before, after, asked in CASES:
        b, a = measure(*before), measure(*after)
        print(f"{number}. {case} (asked: {asked})")
        for formula in FORMULAS:
            values = " to ".join("none" if side[formula] is None else f"{side[formula]:.4f}" for side in (b, a))
            print(f"   {formula} {values:18} {verdict(asked, b[formula], a[formula])}")
