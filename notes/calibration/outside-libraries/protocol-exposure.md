# Protocol: exposure to outside libraries, as one number

Written on 30 December 2026, after the excess measure of
`protocol-excess.md` fell (`excess/results.md`) and before anything below was
measured.

## What the fall taught

1. A number built on the gap between what a package carries and what it needs
   rises when the gap closes from either side. It paid for needing more and
   punished needing less (EdgeSync 23, confluent-kafka-go `d98c1432`).
2. Since Go 1.17 a user who imports one package gets in his build the
   libraries that the package needs, not the `require` list of its module.
   The rest of the list reaches him only through the choice of versions. So
   `needed` is the heavy cost and `carried` a light one.
3. "Public" packages cannot be told from names. Tests and examples counted as
   public, and a rename to `internal` moved the number.
4. No number that rewards a split can stay still under every single import.
   One import can undo a split. The score already accepts this for cycles.
5. A tree that reached the goal, no outside library, had no value.

## The problem, stated again

Every package `p` of the tree counts, programs and `internal` ones too. Files,
libraries, `needed(p)` and `carried(p)` are as in `protocol-excess.md`, and
`needed(p)` lies inside `carried(p)`.

The **exposure** of a package is

    e(p) = |needed(p)| + w · (|carried(p)| − |needed(p)|),   0 ≤ w ≤ 1

A library the package needs counts once. A library that only its module
brings counts `w`. The score does the same with cycles: one that runs at load
costs all, one behind a lazy import costs half.

The number is the mean over the packages of a falling function of the
exposure:

    x = mean of g(e(p)),   g(0) = 1,   g falls towards 0

A tree with no outside library has `x = 1`. A tree with no Go package is not
measured.

## The properties, with their proofs

1. **Monotone.** Keep the set of packages. If no `needed(p)` and no
   `carried(p)` grows, `x` does not fall. If one of them shrinks and its
   weight is not 0, `x` rises. Proof: `e(p) = (1 − w)·|needed(p)| +
   w·|carried(p)|` grows with both sets, and `g` falls.
   It follows that a library that leaves never hurts, a library that comes
   never helps, an import between two packages never helps, a package that
   stops needing a library helps, and with `w > 0` a split that takes a
   library out of a module helps those who stay.
2. **A name changes nothing.** There is no notion of a public package.
3. **A new package pulls `x` towards its own value.** Adding `q` raises `x`
   when `g(e(q)) > x` and lowers it otherwise. A library never helps here
   either: the same package without it would raise `x` more. Every part of
   the score has this property, and it is accepted.

The checker tries to break these, and looks for moves that the three
properties allow and a reader would call wrong: packages merged, a package cut
in two, a clean package deleted.

## The candidates

Six, from three weights and two functions:

- `w` is 0, 1/4 or 1/2.
- **R**: `g(e) = 1 / (1 + e)`. **L**: `g(e) = 1 / (1 + log2(1 + e))`.

They are named R0, R25, R50, L0, L25, L50. With `w = 0` a split is not seen;
those two are there to show whether `carried` is needed at all.

## The data

- **Old sets**, for a first look and not for the decision: everything in
  `results.csv` and `excess/results.csv`. Named cases from them: EdgeSync 23,
  q15co/q15 10 and datachainlab/cross 39 should rise, confluent-kafka-go
  `d98c1432` should fall, cilium/ebpf 116 should rise.
- **New sets**, which decide. Merged pull requests in Go repositories, none
  from a repository of any earlier list, at most two from one repository, at
  least 20 Go files before and after, chosen before anything is measured and
  not left out afterwards:
  - **A3**: the title says that code moves to a Go module of its own or that
    a module is split. The condition is on those after which the tree has
    more `go.mod` files than before. That is read from the trees, before any
    candidate is computed.
  - **B3**: the title says that a third-party library is removed or replaced.
  - **C3**: documentation, from repositories with at least 1000 stars.
- **S2**, not chosen by title: ten Go repositories with at least 1000 stars,
  none of them in `excess/listS.tsv`, five libraries and five programs, and
  the last 30 commits of each without merges.

## What counts as success

1. C3: `x` stays the same in at least nine of ten, and never moves by more
   than 0.01.
2. A3, with more `go.mod` files after: `x` rises in at least half and falls
   in at most one of ten.
3. B3: `x` rises in at least half, and falls in at most one of ten.
4. D: `x` rises in `a0dfb23a` and stays in the other 74.
5. S2: at least 95 of 100 commits move `x` by less than 0.01. Every commit in
   which `x` moves is read. Each must change an import of an outside library,
   a `go.mod` or the place of a package, and in at least nine of ten the
   direction must be the one the change deserves. The checker writes what the
   commit did before he writes which way `x` went.
6. The scale. Over the repositories of C3 and S2, one tree each: at least
   half have `x` between 0.1 and 0.9, and the rank correlation of `x` with
   the number of outside libraries is weaker than 0.8 in size.

The candidate is the one that meets all six. If several do, the one with the
smallest `w`, and of two with the same `w` the one that puts more
repositories between 0.1 and 0.9. If none does, that is the result. No candidate is changed after its
numbers are seen without the change and the reason being written down, and a
changed candidate is tested on pull requests it has not seen.
