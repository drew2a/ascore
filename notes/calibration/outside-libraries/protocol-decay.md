# Protocol: exposure that fades with distance

Written on 30 December 2026, after four measures fell (`excess/`,
`exposure/`, `isolation/`, `direct/`) and before anything below was measured.
This time the mathematics came first.

## The model

A tree is a directed graph. Its nodes are the packages `P` of the tree and
the outside libraries `Λ` it imports. An edge runs from a package to what it
imports, so libraries have no edges out. Let `dist(p, l)` be the length of
the shortest path from package `p` to library `l`: 1 for a direct import, 2
through one package of the tree, and so on. It is infinite when there is no
path.

Every measure tried so far is a function of the **exposure matrix**
`a(p, l)`, one row for a package and one column for a library:

- needs along the tree (`isolation/`): `a = 1` when `dist` is finite;
- direct imports (`direct/`): `a = 1` when `dist = 1`.

## Two ends of one line

Put `a(p, l) = α^(dist(p, l) − 1)`, with `0 ≤ α ≤ 1` and `a = 0` when there
is no path. Then `α = 1` is the first of the two and `α = 0` the second, and
they failed on opposite cases.

- With `α = 1` a wrapper is invisible. `k` packages that imported `l` now
  import `w`, which imports `l`. Every `dist` grew by one and stayed finite.
- With `α = 0` a false wrapper pays in full. One package `deps` that imports
  every library and is imported by all brings every `a` to 0 except its own.

Between the ends both are seen. A real wrapper takes `k` entries from 1 to
`α`. The package `deps` takes every entry of the matrix to `α`, so a package
that imported 3 of 100 libraries goes from 3 to `100·α`.

Removing an edge of the graph never shortens a path. So for any `α`,
**removing an import never raises an entry of the matrix, and adding one
never lowers an entry.** This holds for imports between packages of the tree
too.

## What cannot be had together

Three wishes were written into the earlier conditions:

- **I. Free of size.** Two copies of a tree side by side, sharing nothing,
  score as one copy does. Without this a tree's number falls as it grows.
- **II. No reward for additions.** Adding packages or libraries, with
  whatever they bring, never raises the number.
- **III. Every part counts.** An improvement anywhere in the tree can raise
  the number.

**They cannot all hold.** Let `E` and `F` be two trees and `E ⊕ F` the two
side by side. `E ⊕ F` is `E` with the packages and libraries of `F` added, so
by II `x(E ⊕ F) ≤ x(E)`, and likewise `x(E ⊕ F) ≤ x(F)`. So the number of the
whole is never above the number of its worse part, and by I, with `F = E`, it
can equal it. An improvement in the better part then raises nothing: III
fails. Such a number is ruled by the worst part, like a maximum.

- A mean has I and III and gives up II: clean code added raises it.
- A sum has II and III and gives up I.
- A maximum has I and II and gives up III.

Every part of ascore's score is a mean or a ratio, so each gave up II: new
files outside any cycle raise acyclicity. The four protocols asked this part
for II as well, in conditions such as "a commit that only adds packages moves
`x` by no more than 0.01". No mean can meet that in a small tree. Those
conditions are dropped here, and for this reason only. What stays forbidden
is narrower and can be had: with the packages and libraries fixed, no added
import raises the number.

## The candidates

`e(p) = Σ_l a(p, l)` is the exposure of a package, `N` the number of
packages, `L` the number of libraries.

- **H**: the mean over packages of `1 / (1 + e(p))`.
- **Q**: `1 − sqrt(Σ a / (N · L))`, the form of ascore's `coupling`. Taken as
  1 when the tree has no library.

Each with `α = 1/4` and `α = 1/2`: H25, H50, Q25, Q50. The ends `α = 0` and
`α = 1` are computed beside them for comparison and cannot be chosen.

A library is a repository and files are read as in `protocol-isolation.md`.
All packages count, each with weight 1, as a node of ascore's graph.

Known and accepted: the number depends on how the code is cut into packages;
code copied into the tree in place of a library raises it; a library that
brings twenty others counts as one; a split of a module is not seen; and, by
the section above, new packages or libraries that are better than the mean
raise it.

## The data

New sets, none from a repository of any earlier list, at most two from one
repository, at least 20 Go files before and after, chosen before anything is
measured and not left out afterwards:

- **E3**: the title says a named third-party library is put behind an
  interface, a wrapper or an adapter, or its use is moved out of core code.
- **B6**: the title says a third-party library is removed or replaced.
- **C6**: documentation, from repositories with at least 1000 stars.
- **S5**: ten repositories with at least 1000 stars, five libraries and five
  programs. From each, the last commits without merges, back until 10 of
  them change an import of an outside library in a counted file, or 200
  commits are read.
- **G**, surgery on real graphs: the newest tree of each repository of S5 and
  C6. Two changes are made to the graph by script, not to the code. *Hub*: a
  new package imports every library, and every direct import of a library
  becomes an import of that package. *Wrapper*: for the library with the most
  direct importers, at least two, a new package imports it and those
  importers import the package.

## What counts as success

1. C6: `x` stays the same in at least nine of ten, and never moves by more
   than 0.01.
2. E3: `x` rises in at least half, and at least twice as often as it falls.
   Among those in which some package that is in both trees lost a direct
   import of an outside library and none gained one (read from the trees
   before `x` is computed): it rises in at least nine of ten.
3. B6: `x` rises in at least half, and at least three times as often as it
   falls.
4. G: the hub does not raise `x` in at least nine of ten trees, and the
   wrapper raises it in at least nine of ten.
5. S5, the commits that change an import of an outside library: the checker
   writes from the diff what the commit did and which direction it deserves,
   before he looks at `x`. In at least nine of ten the direction is the
   deserved one.
6. The scale, over the repositories of C6 and S5, one tree each: at least
   half have `x` between 0.1 and 0.9, the distance between the quartiles is
   at least 0.15, the rank correlation with the number of outside libraries
   is weaker than 0.8 in size, and with each of ascore's `coupling` and
   `fan_out` weaker than 0.5.

The candidate is the one that meets all six. If several do, the one with the
most rises for one fall in E3. If none does, that is the result. No candidate
is changed after its numbers are seen without the change and the reason being
written down, and a changed candidate is tested on pull requests it has not
seen.
