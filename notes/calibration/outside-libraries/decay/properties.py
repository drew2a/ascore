#!/usr/bin/env python3
"""Tests the mathematics of ../protocol-decay.md on small graphs and random ones, and prints what results.md quotes.

Usage: properties.py"""
import itertools, random
from decay import ALPHA, CANDIDATES, NAMES, distances, values
from surgery import hub, wrapper

SAME = 1e-12


def random_graph(rng, packages=12, libraries=8):
    names, outside = range(rng.randint(2, packages)), [f"l{i}" for i in range(rng.randint(1, libraries))]
    inner, outer = rng.random() * .4, rng.random() * .5
    imports = {p: [l for l in outside if rng.random() < outer] for p in names}
    return imports, {p: [q for q in names if q != p and rng.random() < inner] for p in names}


def entries(imports, uses, alpha):
    """The exposure matrix, read off one library at a time."""
    result = {}
    for library in set().union(*imports.values()):
        for p, count in distances({p: [l for l in imports[p] if l == library] for p in imports}, uses).items():
            result[p, library] = sum(alpha ** (d - 1) for d in count)
    return result


def disjoint(a, b):
    """Two trees side by side that share nothing."""
    return ({(s, p): [(s, l) for l in g[0][p]] for s, g in enumerate((a, b)) for p in g[0]},
            {(s, p): [(s, q) for q in g[1][p]] for s, g in enumerate((a, b)) for p in g[1]})


def show(title, before, after):
    b, a = values(*before), values(*after)
    print(f"  {title}: " + ", ".join(f"{n} {b[n]:.3f} to {a[n]:.3f}" for n in CANDIDATES))


def monotone(rng):
    lower = raised = tried = 0
    while tried < 2000:
        imports, uses = random_graph(rng)
        outside = sorted(set().union(*imports.values()))
        free = [(p, l) for p in imports for l in outside if l not in imports[p]] + [(p, q) for p in uses for q in uses if q != p and q not in uses[p]]
        if not free:
            continue
        tried += 1
        p, target = rng.choice(free)
        more = {**imports, p: [*imports[p], target]} if isinstance(target, str) else imports
        more_uses = uses if isinstance(target, str) else {**uses, p: [*uses[p], target]}
        for alpha in ALPHA.values():
            b, a = entries(imports, uses, alpha), entries(more, more_uses, alpha)
            lower += any(a[k] < b[k] - SAME for k in b)
        b, a = values(imports, uses), values(more, more_uses)
        raised += any(a[n] > b[n] + SAME for n in NAMES)
    print(f"One import added, 2000 random graphs: an entry fell in {lower}, a candidate or an end rose in {raised}")


def census(edges):
    """The kinds of connected pieces of a graph, up to the names of the nodes. A node is ("p", i) or ("l", i)."""
    kinds = {"one package"}
    for size in range(1, len(edges) + 1):
        for piece in itertools.combinations(edges, size):
            group, rest = set(piece[0]), list(piece[1:])
            while any(set(e) & group for e in rest):
                for e in [e for e in rest if set(e) & group]:
                    group |= set(e)
                    rest.remove(e)
            if rest:
                continue
            packages, libraries = ([n for n in sorted(group) if n[0] == kind] for kind in "pl")
            kinds.add(min(tuple(sorted(({**dict(zip(ps, range(9))), **dict(zip(ls, range(10, 19)))}[a],
                                        {**dict(zip(ps, range(9))), **dict(zip(ls, range(10, 19)))}[b]) for a, b in piece))
                          for ps in itertools.permutations(packages) for ls in itertools.permutations(libraries)))
    return kinds


def three_wishes(rng):
    """x = 1 / (1 + the kinds of connected pieces): free of size, no reward for additions, and not ruled by the worst part."""
    failures, both, ruled = [0, 0, 0], 0, 0

    def part(side):
        nodes = [("p", (side, i)) for i in range(3)] + [("l", (side, i)) for i in range(2)]
        possible = [(a, b) for a in nodes[:3] for b in nodes if a != b]
        return rng.sample(possible, rng.randint(1, 3))

    for _ in range(400):
        e, f = part(0), part(1)
        x = lambda edges: 1 / (1 + len(census(edges)))
        copy = [tuple((kind, (2, i[1])) for kind, i in edge) for edge in e]
        failures[0] += x(e + copy) != x(e)
        failures[1] += x(e + f) > min(x(e), x(f))
        # New packages that are tied to the old ones are additions too.
        old = sorted({n for edge in e for n in edge})
        failures[1] += x(e + [(("p", (3, 0)), rng.choice(old))]) > x(e)
        if census(f) <= census(e) or census(e) <= census(f):
            continue
        both += 1
        better = f if x(f) >= x(e) else e
        other = e if better is f else f
        failures[2] += not any(x(other + [k for k in better if k != gone]) > x(e + f) for gone in better)
        ruled += x(e + f) == min(x(e), x(f))
    print(f"The number that counts kinds of pieces, 400 pairs: I fails in {failures[0]}, II in {failures[1]}. In {both} pairs neither part is\n"
          f"  within the other: no single import of the better part raises the number in {failures[2]}, and the worse part alone gives it in {ruled}")


def moves(rng):
    print("Two copies side by side (wish I)")
    tree = {"a": ["x"], "b": ["x", "y"], "c": []}, {"a": ["c"], "b": ["a"], "c": []}
    show("a tree and two copies of it", tree, disjoint(tree, tree))
    print("The worked cases")
    many = {f"p{i}": ["l"] for i in range(5)} | {"c": []}, {f"p{i}": [] for i in range(5)} | {"c": []}
    show("a wrapper for 5 packages with one library", many, wrapper(*many)[0])
    for libraries in (1, 2, 4, 5, 12, 100):
        graph = {f"p{i}": [f"l{(i * 3 + j) % libraries}" for j in range(min(3, libraries))] for i in range(40)}, {f"p{i}": [] for i in range(40)}
        show(f"the package deps, 40 packages with {min(3, libraries)} of {libraries} libraries", graph, hub(*graph))
    print("Moves that a reader would call wrong")
    clean = {f"c{i}": [] for i in range(8)}
    two = {"a": ["l", "m", "n", "o"], "b": ["l", "m", "n", "o"], **clean}, {"a": [], "b": [], **clean}
    show("wrapper for 2 packages with 4 libraries, 8 clean beside", two, wrapper(*two)[0])
    one = {"a": ["l", "m"], **clean}, {"a": [], **clean}
    show("wrapper for one package with 2 libraries, 8 clean beside", one, wrapper(*one, at_least=1)[0])
    core = {"core": ["l", "m", "n"], **{f"u{i}": [] for i in range(10)}}, {"core": [], **{f"u{i}": ["core"] for i in range(10)}}
    forward = {**core[0], "forward": []}, {"core": [], "forward": ["core"], **{f"u{i}": ["forward"] for i in range(10)}}
    show("a package that only forwards is put between a core and its 10 users", core, forward)
    rename = {"core": [], "m": ["l", "m", "n"], **{f"u{i}": [] for i in range(10)}}, {**core[1], "core": ["m"], "m": []}
    show("the core imports a package that only renames its 3 libraries", core, rename)
    wide = {**{f"p{i}": ["l"] for i in range(10)}, "q": ["l"]}, {f"p{i}": [] for i in range(10)} | {"q": []}
    show("a package begins to import a library that nobody had", wide, ({**wide[0], "q": ["l", "new"]}, wide[1]))
    show("a library that one package used is dropped", ({**wide[0], "q": ["l", "new"]}, wide[1]), wide)
    paths = {"a": ["l"], "b": ["l"], "u": []}, {"a": [], "b": [], "u": ["a", "b"]}
    show("one of two ways to the same library is cut", paths, (paths[0], {**paths[1], "u": ["a"]}))
    port = {"core": ["l"], "main": []}, {"core": [], "main": ["core"]}
    show("the core gets an interface and an adapter, a right move", port, ({"core": [], "adapter": ["l"], "main": []},
                                                                         {"core": [], "adapter": ["core"], "main": ["core", "adapter"]}))
    print("The same moves in random graphs")
    rose, tried = {k: dict.fromkeys(NAMES, 0) for k in ("wrapper", "hub, 5 libraries or more", "hub, 4 or fewer", "forward")}, {}
    for _ in range(2000):
        imports, uses = random_graph(rng)
        libraries = len(set().union(*imports.values()))
        if not libraries:
            continue
        before, wrapped = values(imports, uses), wrapper(imports, uses)
        q = max(uses, key=lambda p: sum(p in u for u in uses.values()))
        made = {("hub, 5 libraries or more" if libraries > 4 else "hub, 4 or fewer"): hub(imports, uses)}
        if wrapped:
            made["wrapper"] = wrapped[0]
        if any(q in u for u in uses.values()):
            made["forward"] = {**imports, "f": []}, {**{p: ["f" if v == q else v for v in uses[p]] for p in uses}, "f": [q]}
        for name, graph in made.items():
            tried[name] = tried.get(name, 0) + 1
            after = values(*graph)
            for n in NAMES:
                rose[name][n] += after[n] > before[n] + SAME
    for name in rose:
        print(f"  {name}, {tried[name]} graphs, rises: " + ", ".join(f"{n} {rose[name][n]}" for n in NAMES))


if __name__ == "__main__":
    rng = random.Random(1)
    monotone(rng)
    three_wishes(rng)
    moves(rng)
