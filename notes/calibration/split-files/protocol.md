# Protocol: files that hold several unrelated modules

Written on 16 December 2026, before any measurement. It belongs to issue 51.
Changes made after the first numbers are listed at the end, with the reason.

## The question

ascore knows which names each import takes from a file. If the importers of a
file fall into groups that share no name, and the groups do not use each other
inside the file, the file may hold several modules. Does this point at the
files that people really split?

## The main rule

Fixed before the measurement.

1. A node is a top-level declaration of the file. Re-exports are not nodes.
2. Two declarations are joined when one importer takes both, or when one uses
   the other inside the file.
3. An import of the whole module is read through its attribute accesses
   (`dates.parse` takes `parse`). If the module object is used in any other
   way, the import is ignored and the file is marked as partly unknown.
   A file that only passes a name on (`export { a } from`, an `__init__.py`
   that imports a name and does not use it) takes nothing. Whoever imports the
   name from it is counted as an importer of the file that declares it.
4. Importers are the scanned files and the test files do not count.
5. A group counts when at least one importer outside the file takes a name
   from it. The file is named when two or more groups count.
6. Left out: files with fewer than two importers, files with fewer than two
   exported declarations, and files that declare only types or only constants.

## The truth

Two sources, and neither looks at the rule.

- **Pull requests.** Merged pull requests whose title says that a file is
  split. They are chosen by title. The control set is documentation and test
  pull requests.
- **The next year.** Trees of well-known repositories one year apart, chosen
  by stars before any measurement.

A file was split when at least two of its declarations, and at least a fifth
of them, are declared in other files afterwards, are gone from the file, and
the declarations of the old file now live in two or more files. A file moved
whole to one place was renamed, not split.

## What is measured

1. Recall: the share of split files that the rule names.
2. Lift: how much oftener a named file is split than an eligible file that is
   not named, at the same size. Size is the rival: if "the longest files" does
   as well, the rule is worth nothing.
3. The cut: how well the groups agree with the real destinations, by the
   adjusted Rand index (1 is the same cut, 0 is chance).
4. The load: how many files the rule names in a repository.
5. A blind judge (GPT, through Codex) reads named files and files of the same
   size that were not named, mixed, and says which hold unrelated modules.

The repositories are cut in two halves by a hash of the name. Variants of the
rule are tuned on the first half only. The second half is measured once.

## Expectations

- The main rule names less than 30 % of the split files: one importer that
  takes a bit of everything joins all the groups.
- Where it names a file, the cut agrees with the real one better than chance,
  with a median index of about 0.3.
- At the same size, a named file is split 1.5 to 2 times as often.
- It names more files than anybody would split: over 3 % of eligible files.
- Python does worse than TypeScript.

## The decision

Worth building as a finding if, on the second half, the lift at the same size
is at least 1.5 with a 95 % interval above 1, and the judge calls at least
half of the named files mixed. Otherwise the issue closes with the numbers.

## Changes after the first look

1. After reading 20 splits found by the first definition on the
   first half. Many were files moved whole, with one common name (`Description`,
   `Args`) that happens to exist elsewhere. Now only names declared once in the
   old tree count, and at least two of the destinations must hold two or more
   names each. The counts of named files for the first 40 pairs had been
   printed by then: the rule named 14 of 98 split files.
2. Fixed on 17 December, before the second half was opened. Three rules are
   measured there, once, and nothing else is chosen from it:
   - the main rule, as written above;
   - the best of the 60 strict variants on the first half: importers that take
     over a third of the taken names join nothing, constants and types join
     nothing inside the file, and the second group has three names or more
     (1.70 on the year pairs, 1.86 on the pull requests);
   - the soft rule of `communities.py`: the best cut of the file has a
     modularity of 0.5 or more (0.91 on the year pairs, 8.73 on the pull
     requests, so the two sources disagree).

   A rule passes only if it passes on the year pairs. Titles choose the files
   that were the most obvious to split.
3. The judge. Codex did not start on the night of the run: Homebrew had
   updated it, and macOS held the new program at launch. The 120 files were
   read by Claude Sonnet instead, in six agents that saw numbered files and
   the question, and knew nothing of the rules. `judge.py ask` still asks GPT.
4. `robust.py` was written after the second half was opened. It checks the
   soft rule's result and chooses nothing.

## Result

No rule passes, so by the decision above the finding is not built.

| | Main rule | Best strict variant | Soft rule | Needed |
| --- | --- | --- | --- | --- |
| Year pairs, first half | 0.89 [0.52, 1.34] | 1.53 [0.68, 2.26] | 0.93 [0.33, 1.61] | |
| Year pairs, second half | 1.41 [1.01, 1.91] | 1.02 [0.68, 1.59] | 1.84 [1.22, 2.74] | 1.5, interval above 1 |
| Pull requests, second half | 0.57 [0.11, 1.41] | 1.61 [0.59, 3.27] | 0.88 [0.14, 2.27] | |
| Judge: mixed among the named | 2 of 30 | not asked | 5 of 30 | 15 of 30 |
| Judge: mixed among their pairs | 0 of 30 | not asked | 1 of 30 | |

The numbers in the first three rows say how many times as often a named file is
split as a file of the same size that is not named.

Limits:

- The rule sees 382 of the 589 files that were split in a year. The rest have
  fewer than two importers or exports, or hold only types or only constants.
- A file that nobody split in a year may still deserve it. The judge is there
  for that, but it is strict: it called 8 of 120 files mixed.
- The judge read files of the main rule that the soft rule does not name. The
  rules agree on 930 of the 3,807 files that the main rule names in the second
  half. Of the 17 judged files that both name, 3 were called mixed.
- In Python, a string or a local variable that has the name of a top-level
  declaration counts as a use of it, so some groups are joined that should not
  be. TypeScript is read by scope. On TypeScript alone the main rule gives 0.83
  and 1.85 on the two halves and the soft rule 0.87 and 2.44, so the halves
  disagree there too.
- 19 of the 713 recorded splits are files moved to a new folder that lost only a
  few names on the way. Without them the main rule gives 0.91 and 1.47 and the
  soft rule 0.93 and 1.83.
- A pull request of several commits merged by rebase is compared with its own
  last commit but one, so an earlier split in it is missed.
- `tar` did not report trees that it unpacked only partly. The scripts now stop
  at such a tree, but this run did not.
- The judge is a Claude model, and so is the author of the rules.
- A split is seen only when whole declarations move under their own names.
- Today's most starred repositories were chosen, so dead ones are missing.

`results/` holds the printed tables, with the first half as it was when the
rules were chosen in `all-variants-*` and complete in the other files.
