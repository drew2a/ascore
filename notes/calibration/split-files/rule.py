"""The rule of issue 51 and the truth it is held against.

`Tree` reads what `ascore facts` (experiment.patch) printed for one tree.
`Tree.files` gives every eligible file with its groups. `splits` compares two
trees and gives the files that people split, without looking at the rule."""
import collections, gzip, json

NOISE = {"logger", "log", "LOG", "default", "main", "T", "P", "R", "K", "V", "_", "__version__", "Props"}


def load(path):
    with gzip.open(path, "rt") as f:
        return json.load(f)


class Union:
    def __init__(self, items):
        self.parent = {i: i for i in items}

    def find(self, a):
        while self.parent[a] != a:
            self.parent[a] = self.parent[self.parent[a]]
            a = self.parent[a]
        return a

    def join(self, a, b):
        self.parent[self.find(a)] = self.find(b)


class Tree:
    def __init__(self, facts):
        self.facts = {f["path"]: f for f in facts}
        self.exported = {p: dict(map(tuple, f["exports"])) for p, f in self.facts.items()}
        self.declared = {p: {n for d in f["decls"] for n in d["names"]} for p, f in self.facts.items()}
        self.passed = {p: self._passed(f) for p, f in self.facts.items()}
        # file -> importer -> names taken; importers that hide what they take
        self.takes = collections.defaultdict(lambda: collections.defaultdict(set))
        self.hidden = collections.defaultdict(set)
        for path, f in self.facts.items():
            self._read(path, f)

    def _passed(self, f):
        """Names a file offers but does not declare: name -> (file, name there)."""
        out = {}
        for b in f["bindings"]:
            target = f["targets"].get(b["spec"])
            if target:
                out[b["prefix"]] = (target[0], None if target[1] else b["name"])
        if f["path"].endswith((".py", ".pyi")):
            return out
        # TypeScript offers only what it exports.
        offered = {}
        for exported, local in f["exports"]:
            if local in out:
                offered[exported] = out[local]
        for exported, spec, name in f["reexports"]:
            target = f["targets"].get(spec)
            if target:
                offered[exported] = (target[0], name)
        return offered

    def origin(self, path, name, seen=()):
        """The file that declares the name, and its name there."""
        if path not in self.facts or (path, name) in seen:
            return None
        local = self.exported[path].get(name)
        if local is not None and local in self.declared[path]:
            return path, local
        seen = (*seen, (path, name))
        if name in self.passed[path]:
            target, there = self.passed[path][name]
            return (target, None) if there is None else self.origin(target, there, seen)
        for spec in self.facts[path]["stars"]:
            target = self.facts[path]["targets"].get(spec)
            found = target and self.origin(target[0], name, seen)
            if found:
                return found
        return None

    def _take(self, importer, path, name, rest):
        """`rest` holds the attributes read after the name, for a module."""
        found = self.origin(path, name)
        if not found:
            return
        target, there = found
        if there is None:
            self._module(importer, target, {r for r in rest})
        elif target != importer:
            self.takes[target][importer].add(there)

    def _module(self, importer, target, rests):
        """The module object was bound; `rests` are the dotted names after it."""
        if target == importer:
            return
        for rest in rests:
            if not rest:
                self.hidden[target].add(importer)
                continue
            name, _, more = rest.partition(".")
            self._take(importer, target, name, {more})

    def _read(self, path, f):
        chains = f["chains"]
        bound = set()
        for b in f["bindings"]:
            target = f["targets"].get(b["spec"])
            if not target:
                continue
            bound.add(b["spec"])
            prefix = b["prefix"]
            rests = {c[len(prefix) + 1:] for c in chains if c == prefix or c.startswith(prefix + ".")}
            if not rests:
                continue  # passes the name on, or never uses it
            if target[1] or b["name"] is None:
                self._module(path, target[0], rests)
            else:
                self._take(path, target[0], b["name"], rests)
        stars = set(f["stars"])
        python = path.endswith((".py", ".pyi"))
        for spec, (target, whole) in f["targets"].items():
            if spec in bound or target == path:
                continue
            if spec in stars:
                # `from x import *` in Python: what the code then reads.
                if python:
                    for c in chains:
                        root, _, rest = c.partition(".")
                        if root not in self.declared[path]:
                            self._take(path, target, root, {rest})
                continue
            if any(spec == s for _, s, _ in f["reexports"]):
                continue
            self.hidden[target].add(path)  # import(), require(), a bare import

    def files(self, tests=False, inside=True, through_code=True, hub=None, drop_kinds=()):
        """Eligible files. The defaults are the main rule of the protocol.

        tests: test files are importers too. inside: uses inside the file join.
        through_code: a statement that declares nothing joins what it uses.
        hub: importers that take more than this share of the taken names join
        nothing. drop_kinds: declarations of these kinds join nothing inside."""
        for path, f in self.facts.items():
            if f["test"]:
                continue
            takes = {i: n for i, n in self.takes[path].items() if tests or not self.facts[i]["test"]}
            decls = f["decls"]
            public = set(self.exported[path].values())
            exported = [d for d in decls if any(n in public for n in d["names"])]
            if len(takes) < 2 or len(exported) < 2:
                continue
            kinds = {d["kind"] for d in exported}
            if kinds <= {"type"} or kinds <= {"const"}:
                continue
            owner = {n: i for i, d in enumerate(decls) for n in d["names"]}
            union = Union(range(len(decls)))
            for i, d in enumerate(decls):  # overloads, redefinitions
                for n in d["names"]:
                    union.join(i, owner[n])
            taken = set().union(*takes.values())
            for names in takes.values():
                if hub and len(names) > hub * len(taken) and len(names) > 2:
                    continue
                nodes = [owner[n] for n in names if n in owner]
                for a in nodes[1:]:
                    union.join(nodes[0], a)
            if inside:
                for i, d in enumerate(decls):
                    if d["kind"] == "code" and not through_code:
                        continue
                    for n in d["uses"]:
                        j = owner.get(n)
                        if j is not None and decls[j]["kind"] not in drop_kinds:
                            union.join(i, j)
            groups = collections.defaultdict(list)
            for i, d in enumerate(decls):
                groups[union.find(i)].append(i)
            users = {}
            for root, members in groups.items():
                names = {n for i in members for n in decls[i]["names"]}
                who = {i for i, t in takes.items() if t & names}
                if who:
                    users[root] = who
            size = lambda root: sum(decls[i]["end"] - decls[i]["start"] + 1 for i in groups[root])
            counted = sorted(users, key=lambda r: (-size(r), r))
            yield {
                "path": path,
                "lines": f["lines"],
                "exports": len(exported),
                "importers": len(takes),
                "hidden": len([i for i in self.hidden[path] if tests or not self.facts[i]["test"]]),
                "groups": [
                    {"names": sorted(n for i in groups[r] for n in decls[i]["names"]),
                     "lines": size(r), "importers": len(users[r])} for r in counted],
                # which group every name is in, the private and unused ones too
                "group_of": {n: union.find(i) for n, i in owner.items()},
            }


def splits(before, after):
    """{path: {name: destination}} for the files that were split."""
    where = collections.defaultdict(set)
    for path, names in after.declared.items():
        if not after.facts[path]["test"]:
            for n in names:
                where[n].add(path)
    once = collections.Counter(n for names in before.declared.values() for n in names)
    out = {}
    for path, names in before.declared.items():
        names = {n for n in names if once[n] == 1}
        if before.facts[path]["test"] or len(names) < 2:
            continue
        stayed = after.declared.get(path, set()) & names
        gone = {}
        for n in names - stayed - NOISE:
            to = {p for p in where[n] if p != path and n not in before.declared.get(p, ())}
            if to:
                gone[n] = to
        if len(gone) < 2 or len(gone) * 5 < len(names):
            continue
        popular = collections.Counter(p for to in gone.values() for p in to)
        destination = {n: max(to, key=lambda p: (popular[p], p)) for n, to in gone.items()}
        destination.update({n: path for n in stayed})
        parts = collections.Counter(destination.values())
        if sum(count >= 2 for count in parts.values()) >= 2:
            out[path] = destination
    return out


def rand_index(truth, guess):
    """Adjusted Rand index of two {name: group}, over the names of both."""
    names = sorted(truth.keys() & guess.keys())
    pairs = lambda c: sum(v * (v - 1) / 2 for v in c.values())
    both = pairs(collections.Counter((truth[n], guess[n]) for n in names))
    a, b = pairs(collections.Counter(truth[n] for n in names)), pairs(collections.Counter(guess[n] for n in names))
    total = len(names) * (len(names) - 1) / 2
    if not total:
        return None
    expected, most = a * b / total, (a + b) / 2
    return 1.0 if most == expected else (both - expected) / (most - expected)
