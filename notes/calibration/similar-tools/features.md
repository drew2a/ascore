# Features of fifteen code-analysis tools and one README-only tool

Every cell comes from a run on 2026-12-21, on small repositories in this folder. "README says" marks what I did not confirm by running. TS, Py, Rs, Go mean TypeScript, Python, Rust, Go. "+cycle" and "-cycle" mean the commit that adds or removes the cycle.

| Tool | 1. Languages read; cycle found | 2. One number | 3. Compare with earlier code | 4. Fail a pull request | 5. Finds; says where | 6. Install; network; LLM | 7. Same twice |
|---|---|---|---|---|---|---|---|
| ascore 0.10.0 | TS, Py, Rs: yes. Go: read. README says also JS, Vue, Svelte, Astro | 0-10000, higher is better. Eight weighted graph metrics | `compare BASE_DIR HEAD_DIR`. No git ref, no saved baseline | `compare`: +cycle exit 1, -cycle 0. README says margin 25 | Cycles, file and line. Layers (needs `ascore.toml`), line. Dead files and exports (needs `entries`), file. No duplication, no complexity | README says PyPI, npm, Docker, binary, cargo (I ran a local build). Ran with network denied. No LLM | Same |
| sentrux 0.5.7 | TS, Py: yes. Rs: missed my cycle (an imported constant, or `super::`); found one between functions with `crate::`. Go: read. README says 52 languages | 0-10000. README says modularity, acyclicity, depth, equality, redundancy | `gate --save`, then `gate`. Saved baseline | `gate`: +cycle exit 1, -cycle 0. `check` needs `rules.toml`, else exit 1 | `gate` gives counts only. `check` with rules names files (cycles, layers) and functions (complexity), no lines. README says duplication counts in the score | Release binary. Downloads grammars at first run; anonymous analytics on by default. Ran offline once provisioned. No LLM for these runs | Same |
| architect 10.0.0 | TS: yes. Py, Rs: read, missed. Go: read. README says also Java, Ruby, PHP | 0-100 and letter. Modularity, coupling, cohesion, layering | No compare run locally. README/help says `pr-review` (needs GitHub token and PR) and history | `check` with rules file: TS +cycle exit 1, -cycle 0. Py +cycle passes. Without the file: exit 1 always | Cycles (TS), file paths, no lines. Banned imports, only as plain strings. No duplication or complexity. README says god classes, leaky layers, dead exports | From source at the tag (npm is older). Ran offline. Analysis needs no LLM; agent commands read API keys (source) | Same |
| archy 0.67.1 | Py: yes. TS, Rs, Go: not read, prints 1.000 "vacuous" | 0-1. Modularity, acyclicity, depth, equality, complexity | `diff --since HEAD~1`, or `snapshot` then `diff`; `score --compare-to` | `diff --since HEAD~1 --strict`: +cycle exit 1, -cycle 0. `check` needs `archy.yaml` | Cycles with lines. Layers (needs yaml) with lines. Exact duplicate functions. Long and complex functions with lines. No dead code found or offered | PyPI. Ran offline. No LLM | Same |
| pyscn 1.34.0 | Py: yes. Others: "no Python files" | 0-100 and grade. Complexity, dead code, duplication, coupling, cohesion, dependencies, architecture, community | None | `check`: exit 1 on complexity, dead code. A cycle passes (0 before and after); `check --select deps` exits 1, then 0 | Cycles with files. Layer violation in `analyze` with no config. Unreachable code, clones, complexity, with lines. Missed unused files and functions | PyPI. Ran offline. No LLM | Same findings and score; one float differs in the last digit |
| fallow 3.59.1 | TS: yes. Py, Rs, Go: 0 files, "No issues" | `health --score`: 0-100 and letter, from deductions. Default run prints a maintainability index | `audit --base HEAD~1` (git ref), or saved baselines | `audit`: +cycle exit 1, -cycle 0. `architecture`: 1, 0 | Cycles, boundaries (needs config), dead files and exports, duplication, complexity; files and lines | npm. Ran offline. No LLM for these runs | Same |
| trellis (commit 9647202) | TS: yes. Py, Rs, Go: 0 files, index 0 | 0-100, lower is better. Complexity, duplication, import cycles | `audit --baseline report.json`, `compare a.json b.json`. Saved report | Exit 0 by default. With `trellis.yaml` policy: +cycle exit 2, -cycle 0 | Cycles, complexity, duplication; files and lines. No dead code, no layers | From source, needs Bun. Ran offline. No LLM | Same |
| unknot 0.2.1 | TS: yes. Py, Rs, Go: refused, exit 2. README says also JS, Vue, Svelte, Astro | `--score`: A-F and knot index (lower is better). Needs 50 files. Weighted findings per file | `.unknot.allow` file of known findings | plain run: +cycle exit 1, -cycle 0 | Cycles with file names, no lines. Rules list has folder layers, tangle, long file. No dead code, duplication, complexity | npm. Ran offline. No LLM | Same |
| madge 8.0.0 | TS: yes (needs `--extensions`). Py, Rs, Go: 0 files, "No circular dependency" | None | None | `--circular`: exit 1 with cycle, 0 without | Cycles, orphan files (`--orphans`); file names, no lines | npm. Ran offline. No LLM | Same |
| dependency-cruiser 18.9.1 | TS: yes (needs `typescript` and a rule). Py, Rs, Go: 0 modules, "no violations". README says also JS, CoffeeScript, LiveScript | None | `--baseline` file, then `--ignore-known` | With an `error` rule: +cycle exit 1, -cycle 0. `warn` rule or `--init` defaults: cycle exits 0 | Cycles, forbidden paths (needs rule), orphans (`--init` config); file names, no lines. No duplication or complexity | npm. Ran offline. No LLM | Same |
| deslop-please 0.3.0 | TS, Py, Rs: yes, but TS missed a cycle through an imported constant. Go: read. README says also JS, Swift, Java, Kotlin, C++ | None (counts errors) | `--update-allow` file, then `--allow` | plain run: Py +cycle exit 1, -cycle 0. TS tiny case 0 and 0 | Cycles and tangles with lines. No dead code, duplication or complexity found. README says size and interface lints | Release binary (README says also cargo, Nix). Ran offline. No LLM | Same |
| codeint 0.14.0 | TS, Py, Rs: yes. Go: read. README says also PHP, Dart, SQL, Shell, C#, CSS | None; a ratio per metric | `diff HEAD~1` (git ref) | `diff`: +cycle exit 1, -cycle 0. `check` exits 0 without budgets | Cycles (files), boundaries (needs config), complexity and duplication with lines, orphan files, unused exports (TS). Py orphans wrong: 10 of 11 | npm. Ran offline. No LLM | Same |
| smackdebt 0.4.1 | TS, Py, Rs: yes. Go: read. README says also C, C++, C#, Java, JS, PHP, Ruby, Vue | None; a verdict sentence and counts | `diff HEAD~1` said "No debt changed" for +cycle and -cycle. `gate --update`, then `gate`, does see it | `gate`: +cycle exit 3, -cycle 0. Plain run exits 0 | Cycles (files), complex functions with lines. No dead code, duplication or layers | Release binary. Ran offline. No LLM | Same |
| knip 6.57.0 | TS: yes. Py, Rs, Go: no `package.json`, exit 2 | None | None | Unused file or export: exit 1. Cycle exits 0 unless `rules.cycles = "error"` (then 1) | Unused files, exports (line), cycles (files). No duplication, complexity, layers | npm. Ran offline. No LLM | Same |
| skott 0.35.12 | TS: yes. Py, Rs, Go: 0 files, "no circular dependencies" | None | None | plain run: exit 1 with cycle, 0 without | Cycles (`-s`), unused files (`-uf`); file names, no lines | npm. Ran offline. No LLM | Same |
| desloppify (README only, not installed) | README says 29 languages; full depth for TS, Py, C#, C++, Dart, GDScript, Go, Rust | README says a score, strict and lenient; mechanical and LLM-reviewed dimensions | README says state in `.desloppify/`; diff-only scanning not supported | README says no built-in gate: read `status --json` and set your own threshold | README says dead code, duplication, complexity, test gaps, naming; `next` names the file. Module boundaries are LLM review | README says PyPI. README says `scan --profile ci` skips subjective phases, so the mechanical part runs without an LLM | Not run |

## How the runs were made

- Folders: `ts`, `py`, `rs`, `go` (one small program each, with a cycle except Go). `rich/` adds dead code, two copied functions of high complexity, a forbidden `domain -> ui` import and an unused file. `big-ts` has 56 files, for the unknot grade.
- Scripts: `env.sh` (exact command per tool, function `run`), `all.sh` (twice per tool), `fix.sh` and `gate.sh` (compare and gate), `rich.py`, `layers.sh`, `nonet.sh`, `probe*.sh`. Raw outputs are in `out/`.
- Commands follow `tools.toml`. HOME was `features/home` (sentrux: `T/sentrux/home`).
- Network: every tool's main command was rerun on `rich/ts` and `rich/py` under `sandbox-exec -p '(version 1)(allow default)(deny network*)'`. Outputs matched, except the pyscn float. Compare and gate commands were not rerun offline.
- Twice: outputs compared with times and timestamps removed, state folders deleted between runs. Small trees only.

Main commands (`T` = tools folder, run in the repository):

```
ascore . ; ascore findings .
HOME=T/sentrux/home sentrux gate --save .
node .../architect/.../cli.js analyze <repo>          (from out/)
archy score . ; archy cycles .
pyscn analyze --json --output - .
fallow
bun trellis/src/cli/main.ts audit <repo>
unknot --score <repo> ; unknot <repo>
madge --extensions ts,js --no-spinner --circular .
depcruise --config tools/speed/compare/depcruise-cycles.json .
deslop-please
codeint check <repo>
smackdebt --color never <repo>
knip --no-progress ; knip --no-progress --cycles
skott --displayMode=raw -s --cwd <repo>
```

## ascore

- `findings .` on TS, Py, Rs: `2 files import each other ... src/a.ts imports src/b.ts: line 1`. Go: `5702 ... There are no findings`.
- `--json` metrics: acyclicity .22, modularity .17, coupling .17, fan_out .13, boundaries .11, dead_code .11, main_sequence .09, depth 0.
- `compare base .` +cycle: `score: 8113 → 4898 (-3215, margin 25) ... FAIL`, exit 1. -cycle: `4898 → 8113 ... ok`, exit 0.
- With `[[layers]]`: `src/domain/price.ts imports src/ui/format.ts: domain imports ui`.
- With `entries`: `No entry reaches src/orphan.ts`, `Nothing imports ... neverUsed`.

## sentrux

- TS `Quality: 6084`, `cycle_count 1`. Py `6683`, 1. Rs `7369`, 0, `3 resolved, 1 unresolved`. Rs with function imports: `cycle_count 1`. With `super::`: 0.
- `gate .` +cycle: `Quality: 7301 -> 6084 ... Cycles: 0 → 1 ... DEGRADED`, exit 1. -cycle: `No degradation detected`, exit 0.
- `check .` without rules: `No .sentrux/rules.toml found`, exit 1.
- With rules: `boundary: src/domain/price.ts imports src/ui/format.ts`, `max_cycles ... src/cycle/a.ts, src/cycle/b.ts`, `max_cc ... src/domain/price.ts:price (cc=97)`.
- Fresh HOME with no network: `Download failed`, then `No language plugins loaded`, and still a score, `Quality: 7850`. The same tree with grammars scores 5195.

## architect

- TS `check` +cycle: `Circular dependencies are strictly forbidden, but 1 were found`, exit 1. -cycle: `All quality gates and boundaries passed! (Score: 96/100)`, exit 0.
- Py `check` with the cycle: `passed! (Score: 88/100)`, exit 0. `anti-patterns` found 0 for `from app.b`, `from .b` and `import app.b`. Its diagram links `a.py` to a separate node `app.b`, not to `b.py`.
- Rs `anti-patterns`: 0 found, both with constant and function imports.
- The TS cycle is printed as `index.ts -> a.ts -> b.ts -> a.ts`; `index.ts` is not in the cycle.
- README rules use `banned_imports: - from: ... to: ...`. That form passed a real violation. The code does `edge.to.includes(banned)`. A plain string `"ui/format"` failed the build.
- `pr-review`: exit 1 locally; the code requires `GITHUB_TOKEN`.

## archy

- TS, Rs, Go: `score: 1.000 (vacuous: 0 internal modules scanned ...)`, exit 0.
- Py: `Cycle of 2 module(s) ... app/a.py:3: app.a -> app.b`.
- `diff --since HEAD~1 --strict` +cycle: `+ cycle: app.a, app.b`, exit 1; without `--strict` exit 0. -cycle: `cycle (resolved)`, exit 0.
- `check`: `Error: no archy.yaml found`, exit 2. With yaml: `app/domain/price.py:1: app.domain.price -> app.ui.format`, exit 1.
- `health`: `app/domain/price.py:4: price: Large Method ... Complex Method`. `duplicates` found an exact copy (`app.one:1 total`, `app.two:1 other`), not two functions that differ by one call.

## pyscn

- Tiny Py: one cycle, health `87 B`. Rich Py: `59 D`, `unreachable_after_return app/cycle/b.py:6`, clone `price.py:4 / cart.py:1`, `domain !> presentation`.
- `check .` on the tiny cycle: `Code quality check passed`, exit 0. `check --select deps .`: `app/a.py:3:1: circular dependency detected`, exit 1.
- `check .` on rich: `price is too complex (73 > 10)`, exit 1.
- `check --select arch`: `No [architecture] layers ... configured; layer rules are not checked`, although `analyze` reports a layer violation.
- Ten runs gave `average_instability` as `0.38888888888888884` eight times and `0.3888888888888889` twice.

## fallow

- TS: `Circular dependencies (1) src/a.ts → b.ts → a.ts`, exit 1. Py, Rs, Go: `dead files 0.0% (0 of 0)`, `No issues found`.
- `health --score` on rich: `29 F, Deductions: circular deps -25.0 · complexity -20.0 · unit size -10.0 · duplication -10.0 · dead files -2.9 · dead exports -2.9`.
- `audit --base HEAD~1` +cycle exit 1; -cycle `No issues in 3 changed files`, exit 0. In a first try the fix left an unused export, and `audit` failed on that.
- With boundaries config: `src/domain/price.ts:1 → src/ui/format.ts (domain → ui)`.

## trellis

- TS: `sloppiness index 12/100 ... import-cycle src/a.ts:1`. Py: `production 0 files`, `unsupported 11 files`, index 0.
- `compare base.json head.json` +cycle: `index: 0/100 → 12/100 (+12) ... findings: 1 new`, exit 0.
- With `policy: failOnNew: [import-cycle]`: `policy new-findings failed`, exit 2; cycle removed, exit 0.

## unknot

- TS: `error[import-cycle]: 2 files import each other`, exit 1. Others: `no TypeScript or JavaScript sources`, exit 2.
- `--score` under 50 files: `not graded`. `big-ts`: `A knot index 11.2 (2 findings)`, after removing the cycle `A knot index 2.8`.
- After `--update-allow` and -cycle: `1 allowed entry is fixed`, exit 0.

## madge

- TS: `Found 1 circular dependency! 1) src/a.ts > src/b.ts`, exit 1. Without `--extensions`: `Processed 0 files`.
- `--orphans` on rich: `src/index.ts`, `src/orphan.ts`.

## dependency-cruiser

- TS: `warn no-circular: src/a.ts → src/b.ts → src/a.ts`, exit 0.
- `error` rule: +cycle exit 1, -cycle exit 0. `--ignore-known` after -cycle: `1 stale known violations`.
- `--init oneshot`: `no-orphans: src/orphan.ts`, `no-circular` as warnings, exit 0.

## deslop-please

- Py and Rs tiny: `error[module-cycle]` with lines, exit 1. TS tiny: `deslop-please: ok`, exit 0. In that program `b.ts` imports only a constant.
- TS with calls both ways: `module-cycle` and `tangle`, exit 1.

## codeint

- `diff HEAD~1` +cycle: `import_cycles ratio rose from 0 to 0.5 ... FAIL (regression)`, exit 1. -cycle: exit 0.
- `check` with the cycle: `Import cycles 0.5 ... ok`, exit 0.
- With boundaries and a zero budget: `zone "domain" is denied from importing zone "ui"`, exit 1.
- Rich Py: `orphan_files: 10` of 11, `app/main.py` included.

## smackdebt

- TS, Py, Rs: `watch circular dependency`. Go: `Clean. Ship it.`
- `diff HEAD~1` after +cycle: `No debt changed. worse 0 · better 0`, exit 0.
- `gate` after +cycle: `worse src/a.ts · file_cycle · watch 0 → 1`, exit 3. -cycle: `better ... 1 → 0`, exit 0.

## knip

- Rich TS: `Unused files (1) src/orphan.ts`, `neverUsed src/ui/format.ts:5:17`.
- `--cycles`: `Circular dependencies (1)`, exit 0. With `{"rules":{"cycles":"error"}}`: exit 1.

## skott

- TS: `(1) circular dependencies found -> src/a.ts -> src/b.ts`, exit 1. `-uf`: `src/orphan.ts`.

## desloppify

- Read from the README at github.com/peteromallet/desloppify. Nothing was installed or run.
