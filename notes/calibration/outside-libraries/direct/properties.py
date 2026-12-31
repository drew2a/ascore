#!/usr/bin/env python3
"""Tests the properties of ../protocol-direct.md on random trees, the condition of property 4, and prints wrong moves.

Usage: properties.py

A tree is a dictionary. A key is a package directory, a value is the list of its imports, or a pair of that list and the
number of files, which is 1 when it is not given. A capital letter is an outside library, a name with a dot is an import
path as it stands, anything else is a package of the tree."""
import os, random, sys, tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from direct import CANDIDATES, G, direct, values

EPS = 1e-12


def path(name):
    return name if "." in name else f"{name}.com/x/y" if name[0].isupper() else f"own.com/r/{name}"


def measure(tree):
    with tempfile.TemporaryDirectory() as root:
        with open(os.path.join(root, "go.mod"), "w") as file:
            file.write("module own.com/r\n")
        for directory, value in tree.items():
            wanted, files = value if isinstance(value, tuple) else (value, 1)
            os.makedirs(os.path.join(root, directory), exist_ok=True)
            for i in range(files):
                with open(os.path.join(root, directory, f"f{i}.go"), "w") as file:
                    file.write("package p\n" + "".join(f'import "{path(name)}"\n' for name in (wanted if i == 0 else [])))
        return direct(root, packages=True)


five, clean3 = list("ABCDE"), {f"c{i}": [] for i in range(3)}
users = {f"p{i}": ["L"] for i in range(4)}
wrapped = {f"p{i}": ["log"] for i in range(4)}
# name, before, after, what a reader asks of the change
CASES = [
    ("four packages with one library go behind a new wrapper", users, {**wrapped, "log": ["L"]}, "up"),
    ("the same, three clean packages beside", {**users, **clean3}, {**wrapped, **clean3, "log": ["L"]}, "up"),
    ("one package with four libraries puts one behind a wrapper, eight clean ones beside",
     {"a": list("ABCD"), **{f"c{i}": [] for i in range(8)}}, {"a": list("BCD") + ["w"], "w": ["A"], **{f"c{i}": [] for i in range(8)}}, "up"),
    ("the same with a mock package of the wrapper that imports the library and a mock library",
     {"a": list("AB"), "b": list("AC"), **clean3}, {"a": ["B", "w"], "b": ["C", "w"], "w": ["A"], "w/mock": ["A", "M"], **clean3}, "up"),
    ("every library goes behind one package that only renames its types, and the packages use those",
     {"a": five, "b": five, "c": list("ABC")}, {"a": ["deps"], "b": ["deps"], "c": ["deps"], "deps": five}, "same"),
    ("a library moves from the program to the core that everybody imports",
     {"main": ["core", "A"], "x": ["core"], "y": ["core"], "core": []}, {"main": ["core"], "x": ["core"], "y": ["core"], "core": ["A"]}, "down"),
    ("a program with five libraries is split into two commands with the same five",
     {"cmd": five, "b": []}, {"cmd": five, "cmd2": five, "b": []}, "same"),
    ("a clean file is cut into ten files", {"a": five, "b": []}, {"a": five, "b": ([], 10)}, "same"),
    ("a file of a package with five libraries is cut into ten files", {"a": five, "b": []}, {"a": (five, 10), "b": []}, "same"),
    ("an adapter for a new library is added, in a package of its own, to a tree with x above one half",
     {"a": ["A"], **clean3}, {"a": ["A"], **clean3, "b": ["B"]}, "not down"),
    ("the same in a tree with x below one half", {"a": five, "b": five}, {"a": five, "b": five, "c": ["F"]}, "not up"),
    ("two packages that import the same library are merged", {"a": ["A"], "b": ["A"], **clean3}, {"a": (["A"], 2), **clean3}, "same"),
    ("a library is replaced by three repositories of one project",
     {"a": ["github.com/o/all"], "b": []}, {"a": ["github.com/o/a", "github.com/o/b", "github.com/o/c"], "b": []}, "same"),
    ("a package with six libraries gets rid of five", {"a": five + ["F"], "b": []}, {"a": ["F"], "b": []}, "up"),
]
VERDICTS = {"up": lambda c: c > EPS, "down": lambda c: c < -EPS, "same": lambda c: abs(c) < EPS,
            "not up": lambda c: c < EPS, "not down": lambda c: c > -EPS}


def random_tree(rng):
    names = [f"p{i}" for i in range(rng.randint(2, 7))]
    return {d: ([n for n in names[i + 1:] if rng.random() < .3] + [l for l in "ABCDEF" if rng.random() < .3], rng.randint(1, 5))
            for i, d in enumerate(names)}


def random_test(rounds):
    rng, broken = random.Random(1), {(n, c): 0 for n in (1, 2, 3, 4) for c in CANDIDATES}
    for _ in range(rounds):
        tree = random_tree(rng)
        x = measure(tree)
        weight = {c: (lambda d, c=c: tree[d][1] if c[1] == "F" else 1) for c in CANDIDATES}
        total = {c: sum(weight[c](d) for d in tree) for c in CANDIDATES}
        fewer = measure({d: ([n for n in w if not n.isupper() or rng.random() < .8], f) for d, (w, f) in tree.items()})
        inner = measure({d: ([n for n in w if n.isupper()], f) for d, (w, f) in tree.items()})
        one = rng.choice(sorted(tree))
        other = measure({**tree, one: (rng.sample("ABCDEFGH", rng.randint(0, 6)), tree[one][1])})
        new = (rng.sample("ABCDEFGH", rng.randint(0, 6)), rng.randint(1, 5))
        joined = measure({**tree, "q": new})
        # Every package that imports A imports a new package instead, and that one imports A and up to two others.
        wrapper = (["A"] + rng.sample("BCDEFGH", rng.randint(0, 2)), rng.randint(1, 5))
        behind = measure({**{d: ([n if n != "A" else "w" for n in w], f) for d, (w, f) in tree.items()}, "w": wrapper})
        for c in CANDIDATES:
            g = G[c[0]]
            broken[1, c] += fewer[c] < x[c] - EPS
            broken[2, c] += abs(inner[c] - x[c]) > EPS or abs(other[c] - x[c]) > weight[c](one) / total[c] + EPS
            share = (new[1] if c[1] == "F" else 1)
            broken[3, c] += abs(joined[c] - (total[c] * x[c] + share * g(len(new[0]))) / (total[c] + share)) > EPS
            gain = sum(weight[c](d) * (g(len([n for n in w if n.isupper()]) - 1) - g(len([n for n in w if n.isupper()])))
                       for d, (w, _) in tree.items() if "A" in w)
            price = (wrapper[1] if c[1] == "F" else 1) * (x[c] - g(len(wrapper[0])))
            if abs(gain - price) > 1e-9:
                broken[4, c] += (behind[c] > x[c]) != (gain > price)
    for number, what in ((1, "1"), (2, "2"), (3, "3"), (4, "4, the condition: gain above price")):
        print(f"property {what}, breaks in {rounds} random trees:", ", ".join(f"{c} {broken[number, c]}" for c in CANDIDATES))


if __name__ == "__main__":
    for case, before, after, asked in CASES:
        b, a = measure(before), measure(after)
        print(f"{case} (asked: {asked})\n   " + "  ".join(
            f"{c} {b[c]:.3f} to {a[c]:.3f} {'' if VERDICTS[asked](a[c] - b[c]) else 'WRONG':5}" for c in CANDIDATES))
    random_test(2000)
