#!/usr/bin/env python3
"""Tests the properties of ../protocol-isolation.md on small trees and on random ones, and prints wrong moves.

Usage: properties.py

A tree is a dictionary. A key is a package directory, a value is the list of its imports, or a pair of that list and the
number of lines, which is 100 when it is not given. A capital letter is an outside library, a name with a slash after a
dot is an import path as it stands, anything else is a package of the tree."""
import os, random, sys, tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from isolation import CANDIDATES, isolation

OWN = "own.com/r"
EPS = 1e-12


def path(name):
    return name if "." in name else f"{name}.com/x/y" if name[0].isupper() else f"{OWN}/{name}"


def measure(tree, mod=(".",), file_name="a.go", require=()):
    with tempfile.TemporaryDirectory() as root:
        for directory in mod:
            os.makedirs(os.path.join(root, directory), exist_ok=True)
            with open(os.path.join(root, directory, "go.mod"), "w") as file:
                file.write(f"module {OWN if directory == '.' else OWN + '/' + directory}\n"
                           + "".join(f"require {name} v1.0.0\n" for name in require))
        for directory, value in tree.items():
            wanted, lines = value if isinstance(value, tuple) else (value, 100)
            os.makedirs(os.path.join(root, directory), exist_ok=True)
            with open(os.path.join(root, directory, file_name), "w") as file:
                # All imports stand on one line, so that the number of lines is the one that is asked for.
                file.write("package p; " + "; ".join(f'import "{path(name)}"' for name in wanted) + "\n" * lines)
        return isolation(root, packages=True)


five = list("ABCDE")
empty = {f"n{i}": ([], 1) for i in range(10)}
copied = {f"third/n{i}": ([], 50) for i in range(10)}
many = {f"p{i}": ["log"] for i in range(8)}

# name, before, after, what a reader asks of the change
OLD_CASES = [
    ("1. a library that one of two packages needs leaves", {"a": ["A"], "b": ["B"]}, {"a": [], "b": ["B"]}, "up"),
    ("1. the last library leaves", {"a": ["A"], "b": []}, {"a": [], "b": []}, "up"),
    ("1. a library comes to a clean package", {"a": ["A"], "b": []}, {"a": ["A"], "b": ["B"]}, "down"),
    ("1. a library comes to a package that needs one", {"a": ["A"], "b": []}, {"a": ["A", "B"], "b": []}, "down"),
    ("1. a package imports another one of its module", {"a": ["A"], "b": ["B"]}, {"a": ["A", "b"], "b": ["B"]}, "not up"),
    ("two packages that need the same five libraries are merged, beside one that needs none",
     {"a": five, "b": five, "c": []}, {"a": (five, 200), "c": []}, "same"),
    ("two packages with a library each are merged, beside one that needs none",
     {"a": ["A"], "b": ["B"], "c": []}, {"a": (["A", "B"], 200), "c": []}, "not up"),
    ("a package with a library is merged into a clean one", {"a": ["A"], "b": []}, {"b": (["A"], 200)}, "down"),
    ("a package with five libraries is cut in two, and both halves need all of them, beside one that needs none",
     {"a": five, "c": []}, {"a": (five, 50), "b": (five, 50), "c": []}, "same"),
    ("one constant of a package with five libraries is cut off into a package of its own",
     {"a": five}, {"a": five + ["k"], "k": ([], 2)}, "same"),
    ("a clean package that nobody imports is deleted", {"a": five, "c": []}, {"a": five}, "not down"),
    ("ten empty packages are added", {"a": five}, {"a": five, **empty}, "not up"),
    ("a library moves from a light package to a heavy one", {"a": five, "b": ["F"]}, {"a": five + ["F"], "b": []}, "same"),
    ("a library moves from a heavy package to a clean one", {"a": five, "b": []}, {"a": five[1:], "b": ["A"]}, "same"),
    ("a library is copied into the tree", {"a": ["A"]}, {"a": ["third/a"], "third/a": ([], 500)}, "same"),
    ("a library of 500 lines is copied into the tree as ten packages",
     {"a": five}, {"a": five[1:] + ["third/n0"], **copied}, "same"),
    ("a library is hidden behind a package of the tree", {"a": five}, {"a": five[1:] + ["f"], "f": (["A"], 10)}, "not up"),
    ("five libraries are put behind one outside library that imports all five", {"a": five}, {"a": ["W"]}, "same"),
    ("a package with five libraries moves to another repository, and its user imports it from there",
     {"a": five, "b": ["a"]}, {"b": ["R"]}, "same"),
    ("a program with five libraries is deleted beside a clean library", {"cmd": five + ["b"], "b": []}, {"b": []}, "same"),
]
NEW_CASES = [
    ("a logging library is wrapped: eight packages import it, then only the wrapper does",
     {f"p{i}": ["L"] for i in range(8)}, {**many, "log": (["L"], 20)}, "up"),
    ("the wrapper goes away again, and eight packages import the library by themselves",
     {**many, "log": (["L"], 20)}, {f"p{i}": ["L"] for i in range(8)}, "down"),
    ("a package of 10 lines that eight packages import takes one library",
     {**many, "log": ([], 10)}, {**many, "log": (["L"], 10)}, "down"),
    ("a package of 800 lines that nobody imports takes one library",
     {"top": ([], 800), "log": ([], 10)}, {"top": (["L"], 800), "log": ([], 10)}, "down"),
    ("a package with six libraries gets rid of five", {"a": five + ["F"], "b": []}, {"a": ["F"], "b": []}, "up"),
    ("100 lines of comment are written in a clean package", {"a": five, "b": []}, {"a": five, "b": ([], 200)}, "same"),
    ("100 lines of comment are written in a heavy package", {"a": five, "b": []}, {"a": (five, 200), "b": []}, "same"),
    ("clean code of 100 lines is added to a heavy package, not to a clean one",
     {"a": five, "b": []}, {"a": (five, 200), "b": []}, "not down"),
    ("half of a heavy package is rewritten in fewer lines, with the same imports",
     {"a": five, "b": []}, {"a": (five, 50), "b": []}, "same"),
    ("code with a library is copied three times instead of being shared, beside clean code",
     {"a": ["A"], "b": []}, {"a": ["A"], "a2": ["A"], "a3": ["A"], "b": []}, "down"),
    ("a clean package is copied three times", {"a": five, "b": []}, {"a": five, "b": [], "b2": [], "b3": []}, "not up"),
    ("one library of github.com is replaced by one of three repositories of the same project",
     {"a": ["github.com/o/all"], "b": []}, {"a": ["github.com/o/a", "github.com/o/b", "github.com/o/c"], "b": []}, "same"),
]
VERDICTS = {"up": lambda c: c > EPS, "down": lambda c: c < -EPS, "same": lambda c: abs(c) < EPS,
            "not up": lambda c: c < EPS, "not down": lambda c: c > -EPS}


def random_tree(rng):
    names = [f"p{i}" for i in range(rng.randint(2, 7))]
    # Go forbids cycles between packages, so a package imports only later ones.
    return {d: ([n for n in names[i + 1:] if rng.random() < .3] + [l for l in "ABCDEF" if rng.random() < .25],
                rng.randint(1, 300)) for i, d in enumerate(names)}


def random_test(rounds):
    rng, broken = random.Random(1), {}

    def count(number, name, wrong):
        broken[number, name] = broken.get((number, name), 0) + wrong

    for _ in range(rounds):
        tree = random_tree(rng)
        fewer = {d: ([n for n in wanted if rng.random() < .8], lines) for d, (wanted, lines) in tree.items()}
        before, after = measure(tree), measure(fewer)
        # A package is cut: a part of its lines goes to a package that imports the same.
        cut = rng.choice(sorted(tree))
        wanted, lines = tree[cut]
        part = rng.randint(0, lines - 1)
        halves = measure({**tree, cut: (wanted, lines - part), "zz": (wanted, max(part, 1))} if part else tree)
        joined = measure({**tree, "q": (rng.sample(list("ABCDEFGH"), rng.randint(0, 3)), rng.randint(1, 300))})
        q = joined["per_package"]["q"]
        for name, g in CANDIDATES.items():
            x = before[name]
            count(1, name, after[name] < x - EPS)
            count(2, name, abs(halves[name] - x) > EPS)
            share = q["lines"] / joined["lines"]
            count(3, name, abs(joined[name] - x - share * (g(len(q["needed"])) - x)) > EPS)
    for number in (1, 2, 3):
        print(f"property {number}, breaks in {rounds} random trees:",
              ", ".join(f"{name} {broken[number, name]}" for name in CANDIDATES))


def show(title, b, a, asked=None):
    print(title + (f" (asked: {asked})" if asked else "") + "\n   " + "  ".join(
        f"{name} {b[name]:.3f} to {a[name]:.3f} {'' if not asked or VERDICTS[asked](a[name] - b[name]) else 'WRONG':5}"
        for name in CANDIDATES))


if __name__ == "__main__":
    for heading, cases in (("MOVES OF THE LAST RUN", OLD_CASES), ("NEW MOVES", NEW_CASES)):
        print(heading)
        for case, before, after, asked in cases:
            show(case, measure(before), measure(after), asked)
    b = measure({"a": five, "b": []})
    show("a go.mod is added in one directory", b, measure({"a": five, "b": []}, (".", "a")), "same")
    show("a package is renamed to internal", b, measure({"internal/a": five, "b": []}), "same")
    kube = {"a": ["k8s.io/api/core/v1", "k8s.io/api/apps/v1"], "b": []}
    show("a missing require line for k8s.io/api is added, and no source file changes",
         measure(kube), measure(kube, require=["k8s.io/api"]), "same")
    show("k8s.io/api, k8s.io/apimachinery and k8s.io/client-go, one project, against one library", measure({"a": ["A"], "b": []}),
         measure({"a": ["k8s.io/api/v1", "k8s.io/apimachinery/x", "k8s.io/client-go/x"], "b": []},
                 require=["k8s.io/api", "k8s.io/apimachinery", "k8s.io/client-go"]))
    print("a_gen.go instead of a.go: packages", b["packages"], "to", measure({"a": five}, file_name="a_gen.go")["packages"])
    random_test(2000)
