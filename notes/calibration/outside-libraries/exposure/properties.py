#!/usr/bin/env python3
"""Tests the properties of ../protocol-exposure.md on small trees and on random ones, and prints wrong moves.

Usage: properties.py

A tree is a dictionary. A key is a package directory, a value is the list of its imports. A capital letter is an
outside library, anything else is a package of the tree. "mod" lists the directories with a go.mod."""
import os, random, sys, tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from exposure import CANDIDATES, exposure

OWN = "own.com/r"
EPS = 1e-12


def measure(tree, mod=(".",), file_name="a.go"):
    with tempfile.TemporaryDirectory() as root:
        for directory in mod:
            os.makedirs(os.path.join(root, directory), exist_ok=True)
            with open(os.path.join(root, directory, "go.mod"), "w") as file:
                file.write(f"module {OWN if directory == '.' else OWN + '/' + directory}\n")
        for directory, wanted in tree.items():
            os.makedirs(os.path.join(root, directory), exist_ok=True)
            with open(os.path.join(root, directory, file_name), "w") as file:
                file.write("package p\n" + "".join(
                    f'import "{name}.com/x/y"\n' if name[0].isupper() else f'import "{OWN}/{name}"\n' for name in wanted))
        return exposure(root, packages=True)


def pairs(report):
    return {d: (p["needed"], p["carried"]) for d, p in report["per_package"].items()}


ONE, A_ALONE = (".",), (".", "a")
five = list("ABCDE")
padding = {f"n{i}": [] for i in range(10)}

# name, before, after, what a reader asks of the change
CASES = [
    # What the properties promise.
    ("1. a library that one of two packages needs leaves", ({"a": ["A"], "b": ["B"]}, ONE), ({"a": [], "b": ["B"]}, ONE), "up"),
    ("1. the last library leaves", ({"a": ["A"], "b": []}, ONE), ({"a": [], "b": []}, ONE), "up"),
    ("1. a library comes", ({"a": ["A"], "b": []}, ONE), ({"a": ["A"], "b": ["B"]}, ONE), "down"),
    ("1. a package imports another one of its module", ({"a": ["A"], "b": ["B"]}, ONE), ({"a": ["A", "b"], "b": ["B"]}, ONE), "not up"),
    ("1. a split frees the package that stays", ({"a": ["A"], "b": []}, ONE), ({"a": ["A"], "b": []}, A_ALONE), "up"),
    ("2. a package is renamed to internal", ({"a": ["A"], "b": []}, ONE), ({"internal/a": ["A"], "b": []}, ONE), "same"),
    # Where property 3 fails as it is written: q is better than x, and x falls, because the others now carry its library.
    ("3. ten packages need five libraries each; a package with one new library, better than the mean, joins",
     ({f"p{i}": five for i in range(10)}, ONE), ({**{f"p{i}": five for i in range(10)}, "q": ["F"]}, ONE), "up"),
    # Wrong moves.
    ("two packages that need the same five libraries are merged, beside one that needs none",
     ({"a": five, "b": five, "c": []}, ONE), ({"a": five, "c": []}, ONE), "same"),
    ("two packages with a library each are merged, beside one that needs none",
     ({"a": ["A"], "b": ["B"], "c": []}, ONE), ({"a": ["A", "B"], "c": []}, ONE), "not up"),
    ("a package with a library is merged into a clean one", ({"a": ["A"], "b": []}, ONE), ({"b": ["A"]}, ONE), "down"),
    ("a package with five libraries is cut in two, and both halves need all of them, beside one that needs none",
     ({"a": five, "c": []}, ONE), ({"a": five, "b": five, "c": []}, ONE), "same"),
    ("one constant of a package with five libraries is cut off into a package of its own",
     ({"a": five}, ONE), ({"a": five + ["k"], "k": []}, ONE), "same"),
    ("a clean package that nobody imports is deleted", ({"a": five, "c": []}, ONE), ({"a": five}, ONE), "not down"),
    ("ten empty packages are added", ({"a": five}, ONE), ({"a": five, **padding}, ONE), "not up"),
    ("ten empty packages are added in a module of their own",
     ({"a": five}, ONE), ({"a": five, **{f"n/{d}": [] for d in padding}}, (".", "n")), "not up"),
    ("a library moves from a light package to a heavy one", ({"a": five, "b": ["F"]}, ONE), ({"a": five + ["F"], "b": []}, ONE), "same"),
    ("a library moves from a heavy package to a clean one", ({"a": five, "b": []}, ONE), ({"a": five[1:], "b": ["A"]}, ONE), "same"),
    ("a library is copied into the tree", ({"a": ["A"]}, ONE), ({"a": ["third/a"], "third/a": []}, ONE), "same"),
    ("a library is copied into the tree as ten packages",
     ({"a": five}, ONE), ({"a": five[1:] + ["third/n0"], **{f"third/{d}": [] for d in padding}}, ONE), "same"),
    ("a library is hidden behind a package of the tree",
     ({"a": five}, ONE), ({"a": five[1:] + ["f"], "f": ["A"]}, ONE), "not up"),
    ("five libraries are put behind one outside library that imports all five",
     ({"a": five}, ONE), ({"a": ["W"]}, ONE), "same"),
    ("a package with five libraries moves to another repository, and its user imports it from there",
     ({"a": five, "b": ["a"]}, ONE), ({"b": ["R"]}, ONE), "same"),
    ("a program with five libraries is deleted beside a clean library",
     ({"cmd": five + ["b"], "b": []}, A_ALONE), ({"b": []}, ONE), "same"),
    ("every package gets a go.mod of its own, and nobody needs less",
     ({"a": ["A"], "b": ["B"], "c": ["C"]}, ONE), ({"a": ["A"], "b": ["B"], "c": ["C"]}, (".", "a", "b", "c")), "none"),
]


def verdict(asked, change):
    ok = {"up": change > EPS, "down": change < -EPS, "same": abs(change) < EPS, "not up": change < EPS,
          "not down": change > -EPS, "none": True}[asked]
    return "" if ok else "WRONG"


def random_tree(rng):
    names = [f"p{i}" for i in range(rng.randint(2, 7))]
    # Go forbids cycles between packages, so a package imports only later ones.
    tree = {d: [n for n in names[i + 1:] if rng.random() < .3] + [l for l in "ABCDEF" if rng.random() < .25]
            for i, d in enumerate(names)}
    return tree, (".", *(d for d in names if rng.random() < .25))


def random_test(rounds):
    """Property 1: imports are removed, and x may not fall. Property 3: a package joins, and x moves towards its value."""
    rng, broken = random.Random(1), {}
    for _ in range(rounds):
        tree, mod = random_tree(rng)
        fewer = {d: [n for n in wanted if rng.random() < .8] for d, wanted in tree.items()}
        before, after = measure(tree, mod), measure(fewer, mod)
        shrank = pairs(before) != pairs(after)
        for name, (_, weight) in CANDIDATES.items():
            change = after[name] - before[name]
            needed_less = before["needed"] > after["needed"]
            if change < -EPS or change < EPS and (needed_less or shrank and weight):
                broken["1", name] = broken.get(("1", name), 0) + 1
        joined = measure({**tree, "q": rng.sample(list("ABCDEFGH"), rng.randint(0, 3))}, mod)
        n, c = pairs(joined)["q"]
        for name, (g, weight) in CANDIDATES.items():
            towards, change = g(n + weight * (c - n)) - before[name], joined[name] - before[name]
            if towards > EPS and change < EPS or towards < -EPS and change > -EPS:
                broken["3", name] = broken.get(("3", name), 0) + 1
    for number in "13":
        print(f"property {number}, breaks in {rounds} random trees:",
              ", ".join(f"{name} {broken.get((number, name), 0)}" for name in CANDIDATES))


if __name__ == "__main__":
    for case, before, after, asked in CASES:
        b, a = measure(*before), measure(*after)
        print(f"{case} (asked: {asked})\n   " + "  ".join(
            f"{name} {b[name]:.3f} to {a[name]:.3f} {verdict(asked, a[name] - b[name]):5}" for name in CANDIDATES))
    b, a = measure({"a": five}), measure({"a": five}, file_name="a_gen.go")
    print("a file is renamed to a_gen.go: packages", b["packages"], "to", a["packages"], " R25", b["R25"], "to", a["R25"])
    random_test(2000)
