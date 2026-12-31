# Protocol: one number for the outside libraries nobody asked for

Written on 30 December 2026, after the first run (`results.md`) and before
anything below was measured.

## Why a second protocol

The footprint of `protocol.md` met its conditions and still failed. In 12 of
its 42 falls no module lost a library: the mean fell because files moved to a
new small module. It is a mean of a count, so new files with few libraries
improve it, and it says nothing of who needs what. It also is not a number
between 0 and 1, so it cannot be a part of the score.

## The problem, stated

A Go module is what a user takes. Whoever imports one package of a module
gets the `require` list of the whole module. So each package has two sets of
outside libraries:

- `needed(p)`: the libraries that `p` imports, and those that the packages of
  the tree it imports need, and so on along the imports.
- `carried(p)`: the libraries that any package of the module of `p` needs,
  and those carried by the modules of the tree that this module imports.

`needed(p)` is inside `carried(p)`. The **excess** of `p` is what is carried
and not needed: `e(p) = |carried(p)| − |needed(p)|`.

Only **public** packages count: those a user can import. A `package main`
cannot be imported, and neither can a package with `internal` in its path.
They take part in `needed` and `carried` of the public ones and have no
excess of their own. A tree with no public package, or where no public
package carries a library, is not measured.

Files and outside libraries are read as in `protocol.md`. A package is a
directory, as in ascore.

## The properties the number must have

`x` is the number, between 0 and 1, and 1 is best.

1. **A library that leaves never hurts.** Remove every import of a library
   from a tree and change nothing else: `x` does not fall.
2. **A library that comes never helps.** Add an import of a new library to
   one package: `x` does not rise.
3. **A split helps.** Move the only packages that need a library to a module
   of their own, when other public packages stay behind: `x` rises.
4. **A split that frees nobody does not help.** Give a module of their own to
   `package main` programs or examples, while every public package carries
   what it carried: `x` stays.
5. **A new program does not help.** Add a `package main` with libraries of
   its own in a new module: `x` stays.
6. **It is stable.** In a tree of 300 packages one import added or removed
   moves `x` by no more than 0.01.

A tree that only grows by public packages that need all they carry may raise
`x`. Every part of the score has that property (new files outside any cycle
raise acyclicity), and it is not asked otherwise here.

## The candidates

`N` is the number of public packages, and the sums are over them.

- **M1**: `Σ needed / Σ carried`.
- **M2**: the mean of `needed(p) / carried(p)`, taken as 1 where nothing is
  carried.
- **M3**: `1 − sqrt(Σ e / (N · L))`, where `L` is the number of outside
  libraries of the whole tree.
- **M4**: `1 / (1 + Σ e / N)`: one over one plus the mean excess.

The checker may add a candidate, and says why. A candidate that breaks one of
the six properties is out.

## The data

- **The properties** are tested on trees built for the purpose, small ones
  and one of 300 packages.
- **Old sets**, for a first look only, because they shaped the idea: A, B, C
  and D of `results.csv`, and among them the 12 falls of A in which no module
  lost a library.
- **New sets**, which decide. Merged pull requests in Go repositories, none
  from a repository of the old lists, at most two from one repository, at
  least 20 Go files before and after, chosen before anything is measured and
  not left out afterwards:
  - **A2**: the title says that code moves to a Go module of its own or that
    a module is split.
  - **B2**: the title says that a third-party library is removed or replaced.
  - **C2**: documentation, from repositories with at least 1000 stars.
- **S**, not chosen by title: ten Go repositories with at least 1000 stars
  whose README offers them as a library to import, five with one module and
  five with more, and the last 30 commits of each without merges.

## What counts as success

For a candidate that kept the six properties:

1. C2: `x` stays the same in at least nine of ten, and never moves by more
   than 0.01.
2. A2, where `x` is measured before and after: it rises in at least half and
   falls in at most one of ten.
3. B2, the same: it rises at least twice as often as it falls, and falls in
   at most one of ten.
4. Old sets: `x` rises in `a0dfb23a` and stays in the other 74 commits of D.
   Of the 12 falls where no module lost a library, `x` stays in at least 9.
5. S: every commit in which `x` moves changes an import of an outside
   library, a `go.mod`, or the place of a package. One that does not is a
   fault of the measure.
6. `x` is measured in at least half of the trees of C2 and S.

If no candidate passes, that is the result. No candidate is changed after its
numbers are seen without the change and the reason being written down, and a
changed candidate is tested on pull requests it has not seen.
