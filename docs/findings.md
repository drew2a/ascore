# The findings

`ascore findings <dir>` lists what lowers the score, one finding after another,
the one worth most first. The text shows 20 of them, and `--limit` changes
that. `--json` prints all. `--kind` keeps one kind and can be repeated.

| Kind | What it is | What the fix is |
| --- | --- | --- |
| `cycle` | Files that import each other when they load. | Remove the listed imports. Without them the cycle is gone. |
| `potential-cycle` | The same through imports inside a function or used only as types. It costs half. | Write `import type` where that is enough, and remove the other listed imports. |
| `boundary-violation` | An import that the `packages` or `layers` of `ascore.toml` forbid. | Remove the import. |
| `god-file` | A file that imports more than 15 files. | Split it. |
| `unreachable-file` | A file that no entry reaches. Needs `entries`. | Delete it, or make it an entry. |
| `unused-exports` | Exported names that nothing imports. Needs `entries`. | Delete them, or stop exporting them. |

## Where

Every import comes with its line and its specifier. The same import can be
written in several places, and then all of them are listed. For Python the
specifier `app.models:User` means `from app.models import User`.

## Which imports to remove from a cycle

A large group of files is seldom held together by one import. ascore looks for
a small set of imports without which no cycle is left. The set is not always
the smallest one, because finding that takes too long. ascore cannot know which
of two imports is the wrong one in your design either. When the list names an
import that should stay, cut the loop at another place and run ascore again.

The first 20 imports are in the order that frees the most files soonest. An
import that frees no file by itself is still needed for the ones after it.

The potential cycles are listed as they are once the cycles are gone.

## The points

- For cycles and boundary violations ascore takes the imports out of its graph
  and scores it again. A step can lose a few tenths of a point, because the
  removed import also counted for other parts of the score.
- For god files and dead code the points come from the formula of that part
  alone.
- Deleting an unreachable file can cost points. That happens when other
  unreachable files use its exports, because dead code is measured as a share.
  Delete those files together.
- The points of two findings do not add up exactly.

The edit that removes the import may add others. Run ascore again after it.

## What a pull request added

`ascore compare <base> <head> --findings` lists only what the head has and the
base does not. The points are those that the head gains back.

- A cycle is listed when an import that the base does not have lies on a loop,
  and such imports are named. Without them the new loops are gone and the
  cycles of the base are as they were. An import that the base had inside a
  function is new when the head runs it at load, and then the points are for
  moving it back. All lines that import the file are listed, the old ones too. In Python a new `__init__.py` makes old imports run it. Such
  an old import is named only when no import written in the head breaks the loop.
- An import inside a function or for types is not listed when its two files
  are already in one cycle at load. It costs nothing there.
- A god file is listed when it is over the budget and imports more files than
  in the base. Only the new imports are named.
- A boundary violation, an unreachable file and an unused export are listed
  when the base does not have them.

Files are known by their path. When a pull request moves a file that was in a
cycle, the cycle is listed as new.

A score can drop without any finding. The next section says why.

## What is not listed

Modularity, coupling and the distance from the main sequence belong to the
whole tree, and no single place in the code is their cause. They are in
`ascore --json`.

## The JSON

`findings_version` goes up when a field changes its meaning or goes away. A new
field or a new kind does not raise it.
