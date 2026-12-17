# Protocol: does the score see what Rust programmers call a cycle?

Written on 17 December 2026, before any pull request was measured. It belongs
to issue 5.

## The question

Files of one Rust crate may import each other in a circle, and in well-known
repositories 40 to 74 % of them do. When people say in a pull request that
they break such a circle, does ascore see it?

## The rules under test

- A path in `use` or in code is an import. `mod x;` is not.
- A path through `pub use` ends at the file that declares the item.
- Code under `#[cfg(test)]` is not read.
- The formula is that of score version 6, unchanged.

## The sets

- **A.** Merged pull requests in Rust repositories whose title says that a
  cycle between modules or imports is removed. The title must name modules or
  imports, or an architecture: a cycle between crates is another matter. Left
  out by title: detectors of cycles, and web, Python or desktop front ends.
- **C.** Merged pull requests whose title speaks of documentation.

Both: at most three from one repository, at least 20 files before and after.
In A the pull request must change Rust files outside tests. None is left out
after its score is seen.

## What counts as success

1. A: acyclicity rises in at least half and falls in at most a tenth.
2. A: the score rises at least three times as often as it falls.
3. C: the score does not move by more than 25 points, the margin of
   `compare`, in any, and stays the same in at least nine of ten.

All three must hold for cycles to keep their full weight in Rust. If only the
first fails, the causes are read case by case before anything is decided.

For comparison, Python: acyclicity rose in 32 of 59 and fell in 4.
