# Known structural cleanups: cases and predictions (written before any measurement)

All evidence pages were opened through the GitHub API (gh) on 2026-12-14. "fp" = first-parent of the default branch.
Prediction notation: score = total ascore; "up" means expected to rise. Sub-metrics: acyclicity (A), modularity (M), coupling (C), fan_out (F), depth (D), main_sequence (S).
Months before/after are measured around the start and end dates. No other restructuring sources were found with a clear "before/after"; no maintainer-admitted degradation (reverse case) was found that I could verify (see report).

## 1. microsoft/TypeScript: namespaces to modules (control case, expected to fall)
- Done: the compiler source was converted from global namespaces to ES modules.
- Evidence: https://github.com/microsoft/TypeScript/pull/51387 : "This is it; the PR that converts the TypeScript repo from namespaces to modules."
- Before: d83a5e1281379da54221fe39d5c0cb6ef4d1c109 (first parent of merge, 2022-11-07). After: 1d96eb489e559f4f61522edb3c8b5987bbe948af (merge, 2022-11-07).
- Scopes: whole repo and src/compiler.
- Prediction: namespaces share names without import statements, so before the change ascore sees almost no edges. After it, real imports appear and the compiler has many real cycles. Expected: A DOWN, files_in_cycles UP, total score DOWN. This is an artefact of the invisible namespace graph; if the tool reads structure correctly the number should not "rise" here. Stated as control.

## 2. cornerstonejs/cornerstone3D: remove all circular dependencies (core)
- Done: restructured imports so that package core has no circular dependency, partly also tools.
- Evidence: https://github.com/cornerstonejs/cornerstone3D/pull/1433 : title "remove all circular dependencies"; body: "no circular dep in core".
- Before: de2d08d4edbae4ca48831cc44a57737717b10b22 (2024-08-21). After: 002a9f2f08d28d5d33038360aab9315eaba2f933 (merge, 2024-08-22; merged to branch beta, not on the fp of main, so the monthly commits use main).
- Scopes: whole repo and packages/core.
- Prediction: A UP, files_in_cycles DOWN (strongly in packages/core); total score UP.

## 3. KittyCAD/modeling-app: circular dependencies removed
- Done: removed every cycle reported by their tooling, de-duplicated selection types.
- Evidence: https://github.com/KittyCAD/modeling-app/pull/8440 : "Removed all circular dependencies identified by our tooling."
- Before: 92e9a4b65c0812d1850fe6f482677fe7b8a61de1 (2025-09-30). After: 52373a830e9e6ad8a9e29e9562dc3d42dabf6c2c (2025-09-30), both fp of main.
- Scopes: whole repo and src.
- Prediction: A UP, files_in_cycles DOWN; total UP.

## 4. MetaMask/metamask-extension: epic "Remove Circular Dependencies"
- Done: 16-month multi-PR effort that took the tracked cycle list (development/circular-deps.jsonc) to empty and hoisted shared code to remove layer violations.
- Evidence: https://github.com/MetaMask/metamask-extension/issues/29736 : "This Epic aims to address and systematically eliminate all circular dependencies"; last PR #42594 titled "... cycle THE LAST ONE".
- Before: a6a91d5a84d5b188579346c4880cdaea62d1ebb4 (2025-01-16, day after the epic). After: 232b669d4694168f4b94013a64b1e16b06b24e40 (2026-05-14). Both fp of main.
- Scopes: whole repo and ui.
- Prediction: A UP strongly, files_in_cycles DOWN to near 0; total UP. (Their tooling counted type imports; NEW erases them, so the "before" level may already be lower under NEW.)

## 5. grafana/grafana: tracking issue "Reduce circular dependencies" (ongoing)
- Done: from 2026-01-30 on, dozens of small PRs ("Chore: fix circular dependency ...") work down per-area lists of madge cycles.
- Evidence: https://github.com/grafana/grafana/issues/117123 : "Circular dependencies negatively impact our tooling and developer feedback loops." (sub-issue #117124 lists core cycles).
- Before: b01583d01f7dbefc7d10b571fdb57ee55755d363 (2026-01-30). After: fd32c6ab47d3440b841f8736bd5d5a81c81c4c63 (2026-12-14, current head; the effort is still open, so no months after exist).
- Scopes: whole repo and public/app.
- Prediction: A UP modestly, files_in_cycles DOWN modestly; total UP by a small amount (the tree is huge, a few dozen files change).

## 6. toeverything/blocksuite: remove circular dependency (blocks package)
- Done: progressive removal of circular imports in packages/blocks and block-std, with a CI check added.
- Evidence: https://github.com/toeverything/blocksuite/issues/2689 : "we can handle this in a progressive way, removing circular imports using multiple PRs." Closed by PR #4214 "refactor: remove circular deps". Issue opened with "Found 46 circular dependencies!".
- Before: e23384f1e186b6b89c3473660b3d4e28d1af3482 (2023-05-23). After: 56b3636800deaef0ac3d913c4e69e1a3f213cec7 (2023-08-18). Both fp of main.
- Scopes: whole repo and packages/blocks.
- Prediction: A UP, files_in_cycles DOWN in packages/blocks; total UP.

## 7. n8n-io/n8n: move backend config into its own package
- Done: config code moved to a new package @n8n/config so that core and nodes-base can use it without a cycle with cli.
- Evidence: https://github.com/n8n-io/n8n/pull/9325 : "so that we can use the config on all backend packages (like `core` and `nodes-base`) without creating a circular dependency with `cli`."
- Before: 1d5b9836cab5e89b7e5e0b7b5a51a36e03e11c23 (2024-07-05). After: c7d4b471c4798ddb908c119f76a9b8d7d1d9c075 (2024-07-05). Both fp of master.
- Scopes: whole repo and packages/cli.
- Prediction: small change. The cycle was between packages and was avoided rather than removed, so A roughly unchanged; M slightly UP (config in its own directory); total roughly flat to slightly UP. Weak case.

## 8. excalidraw/excalidraw: separate element logic into standalone packages
- Done: created @excalidraw/common and @excalidraw/element out of the editor package; rule added that they must not import from @excalidraw/excalidraw.
- Evidence: https://github.com/excalidraw/excalidraw/pull/9285 : "created `@excalidraw/element` package for elements related domain logic"; "enforce rule that `@excalidraw/common` and `@excalidraw/element` should not depend on anything from `@excalidraw/excalidraw`".
- Before: a18f059188b8dd978a9162cf5c70ac725025910b (2025-03-26). After: 432a46ef9ee13afe47530e857a259acde4d0fd59 (2025-03-26). Both fp of master.
- Scopes: whole repo and packages.
- Prediction: M UP (imports now stay inside new package directories), directories count UP, A roughly unchanged; total UP.

## 9. xtermjs/xterm.js: import/no-cycle lint rule and break cycles in src/common
- Done: enabled a no-cycle lint rule and moved shared types so that src/common has no cycles.
- Evidence: https://github.com/xtermjs/xterm.js/pull/5969 : "Relocate shared types and dependencies to remove cycles under src/common"; issue #5897 "Add lint rule to prevent cycling dependencies".
- Before: 936442c813eb497af957409c224ed0e250600640 (2026-05-31). After: ddf2b7d091e1efa80777764b4d4a40d4a472bb3b (2026-05-31). Both fp of master. Note: the PR before it (#5966) removed TypeScript path mappings in favour of relative imports and is in the "before" state.
- Scopes: whole repo and src/common.
- Prediction: A UP and files_in_cycles DOWN, mostly in src/common; total UP slightly in the whole repo, clearer in src/common.

## 10. microsoft/playwright: dependency checker between source directories (2020)
- Done: added a script that disallows imports across directories (impl to rpc) and moved code so the rules hold (rpc client isolated, browserPaths to utils, chromium into src/server/chromium).
- Evidence: https://github.com/microsoft/playwright/pull/3182 : "This will be used to disallow cross-directory imports, for example from impl to rpc."; #3199 "disallow deps into rpc client from outside"; #3584 "move browserPaths to utils, enforce more deps"; #3592 "improve check-deps".
- Before: 20b7cff93516906b76e5570bfd132a1f3dfa0989 (2020-07-27, parent of #3182). After: 43893cc0f8c4cf7401d82567459db8f2c41dc4e7 (2020-08-23, #3592). Both fp of main.
- Scopes: whole repo and src.
- Prediction: M UP; A unchanged or UP; total UP. (The tree may be below 30 files at the start: sanity-check.)

## Reverse cases
None selected. No maintainer statement of a structural degradation with checkable dates was found in the time spent (searches for "merge back", "consolidate packages" returned nothing usable).
