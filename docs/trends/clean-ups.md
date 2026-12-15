# Ten documented clean-ups

Each chart shows one repository from a year before a clean-up its maintainers announced to a year after it, one point a month. The orange line marks the clean-up, or a band when it took months. The vertical axis is the change since the first point of the chart; no chart prints a score, and the charts cannot be compared with one another.

The ten were chosen before anything was measured, and the expected direction of each was written down first. All ten are here, the flat ones too.

| Repository | What the maintainers did | Expected | Change at the clean-up | Largest other monthly move |
| --- | --- | --- | --- | --- |
| cornerstonejs/cornerstone3D | [Removed all circular dependencies in one pull request](https://github.com/cornerstonejs/cornerstone3D/pull/1433) | up | +1445 in one month | 275 |
| toeverything/blocksuite | [Removed circular imports over three months](https://github.com/toeverything/blocksuite/issues/2689) | up | +1370 over the band | 1198 |
| MetaMask/metamask-extension | [Removed circular dependencies over sixteen months](https://github.com/MetaMask/metamask-extension/issues/29736) | up | +806 over the band | 398 outside the band |
| xtermjs/xterm.js | [Removed the last cycles under `src/common`](https://github.com/xtermjs/xterm.js/pull/5969) | up | +237 in one month | 370 |
| grafana/grafana | [Removing circular dependencies, still going](https://github.com/grafana/grafana/issues/117123) | up | +223 over the band | 93 outside the band |
| excalidraw/excalidraw | [Cut the code into packages with rules between them](https://github.com/excalidraw/excalidraw/pull/9285) | up | +210 in one month | 322 |
| microsoft/playwright | [Added rules on imports between directories](https://github.com/microsoft/playwright/pull/3182) | up | +96 over the band | 654 |
| KittyCAD/modeling-app | [Removed the circular dependencies their tooling found](https://github.com/KittyCAD/modeling-app/pull/8440) | up | +98 in one month | 827 |
| n8n-io/n8n | [Moved the configuration into its own package](https://github.com/n8n-io/n8n/pull/9325) | flat | +12 in one month | 132 |
| microsoft/TypeScript | [Moved the compiler from namespaces to modules](https://github.com/microsoft/TypeScript/pull/51387) | not measured before | none | 72 |

The clean-up is the largest move on the chart, or close to it, for cornerstone3D, blocksuite, MetaMask and Grafana. For the others it is visible but smaller than some move nobody announced.

## cornerstonejs/cornerstone3D

![Architecture trend of cornerstonejs/cornerstone3D](clean-ups/cornerstone3D.svg)

The step is two months after the line: the commit was made on the branch of the next major version and reached the default branch in October 2024.

## toeverything/blocksuite

![Architecture trend of toeverything/blocksuite](clean-ups/blocksuite.svg)

The repository was a few dozen files at the start of the chart, and the early months swing for that reason.

## MetaMask/metamask-extension

![Architecture trend of MetaMask/metamask-extension](clean-ups/metamask-extension.svg)

The repository grew by more than half during the work.

## xtermjs/xterm.js

![Architecture trend of xtermjs/xterm.js](clean-ups/xterm.js.svg)

With `score_version` 3 this clean-up lost 203 points, because the longest chain grew when the cycle was cut. That is why depth has no weight now.

## grafana/grafana

![Architecture trend of grafana/grafana](clean-ups/grafana.svg)

Much of the work is marking type-only imports with `import type`.

## excalidraw/excalidraw

![Architecture trend of excalidraw/excalidraw](clean-ups/excalidraw.svg)

## microsoft/playwright

![Architecture trend of microsoft/playwright](clean-ups/playwright.svg)

The rules came with a month up and a month down. The large fall in April 2021 is a later change.

## KittyCAD/modeling-app

![Architecture trend of KittyCAD/modeling-app](clean-ups/modeling-app.svg)

More than half of the files in cycles had left them five months earlier, in April 2025, and that step is the largest on the chart.

## n8n-io/n8n

![Architecture trend of n8n-io/n8n](clean-ups/n8n.svg)

A small move of a few files; no change was expected.

## microsoft/TypeScript

![Architecture trend of microsoft/TypeScript](clean-ups/TypeScript.svg)

Before the move the files saw one another without imports, and 20 files of 658 were joined by an import. ascore gives such a tree no score, so the chart begins after the move.

The charts were measured on 2026-12-15 by ascore 0.4.0, `score_version` 4, with `tools/history/history.py` and its options `--since`, `--until` and `--mark`.
