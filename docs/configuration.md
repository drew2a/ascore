# What is scanned, and how to change it

ascore scans files with the extensions `ts tsx mts cts js jsx mjs cjs vue svelte astro py pyi rs go`.

It skips these by default:

- everything the `.gitignore` files inside the scanned directory ignore, and
  hidden files and directories (`.next`, `.turbo`, …);
- dependencies, build output and generated code: `node_modules`,
  `bower_components`, `vendor`, `*.min.js`, `*.generated.*`, `*.gen.*`,
  `__generated__`, `site-packages`, `__pycache__`, `venv`, `*_pb2.py`,
  `*_pb2_grpc.py`, `*_pb2.pyi`. JavaScript and TypeScript files are also
  skipped under `dist`, `build`, `out` and `coverage`, and Python files under
  `build/lib`, `build/lib.*` and `build/bdist.*`. A Python package may be
  called `build`, and it is scanned;
- tests: `*.test.*`, `*.spec.*`, `*.e2e.*`, `*.stories.*`, and the
  directories `__tests__`, `__mocks__`, `__fixtures__`, `__snapshots__`,
  `test`, `tests`, `e2e`, `fixtures`, for JavaScript and TypeScript files
  `cypress` and `playwright`, and for
  Python `test_*.py`, `*_test.py`, `conftest.py`. Tests import
  the application on purpose, and that says nothing about its architecture.
  They are still read for the names they import, so that an export only a
  test uses is not reported as unused. They are never counted or scored.

## Options

`ascore <dir>` scores a directory, the current one by default. It exits 0 when
the scan succeeds and 2 on an error, such as a missing directory.

| Option | Effect |
| --- | --- |
| `--exclude <glob>` | Also skip paths that match the pattern. It can be given more than once. The syntax is that of `.gitignore`, relative to the scanned directory. `docs` skips every file or folder named `docs` at any depth, `/docs` skips only the one at the root, and `legacy/**/*.js` skips the JavaScript files under `legacy`. |
| `--include-tests` | Scan the test files too. |
| `--no-default-excludes` | Drop the built-in lists above. `.gitignore` still applies. |
| `--timing` | Print the time of each phase to standard error. |
| `--edges` | Print the graph instead of the score, as JSON: `files` lists the scanned files, and each pair in `edges` holds the positions in that list of a file and of a file it imports. For Go a file here is a package. |

## `ascore.toml`

The same settings can live in an `ascore.toml` at the root of the scanned
directory. The file is optional, and command-line options add to it.

```toml
exclude = ["docs", "legacy/**"]
include_tests = false
default_excludes = true

# Files nothing imports by design: the roots of the graph. Dead code is
# measured only when this is set.
entries = ["/src/main.tsx", "/worker/src/index.ts", "/bot/*.mjs"]

# Parts of the tree that may not be imported from outside themselves.
packages = ["/src", "/worker", "/bot"]

# Lowest first. A file may import its own layer or a lower one.
[[layers]]
name = "logic"
paths = ["/src/*.ts"]

[[layers]]
name = "components"
paths = ["/src/components"]

[compare]
margin = 25
allow_new_cycles = false
allow_new_violations = false
```

`entries`, `packages` and the `paths` of each layer use the same `.gitignore`
syntax as `exclude`, relative to the scanned directory. A pattern that does
not parse is an error that names it, with exit 2. There are no command-line
options for them. Without `entries` the dead-code metric is not measured and
the test files are not read at all, and that makes the scan faster.
