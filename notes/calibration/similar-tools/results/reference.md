
## typescript, set K

Left out: 0 with fewer than 20 source files, 0 not fetched.

The tool's number:

| Tool | Pull requests | Better | Same | Worse | Not read | Exactly same |
|---|---:|---:|---:|---:|---:|---:|
| ascore | 10 | 7 | 2 | 0 | 1 | 0 |
| sentrux | 10 | 4 | 2 | 4 | 0 | 0 |
| architect | 10 | 1 | 4 | 5 | 0 | 4 |
| fallow | 10 | 6 | 3 | 1 | 0 | 1 |
| trellis | 10 | 0 | 7 | 2 | 1 | 7 |
| unknot | 10 | 4 | 0 | 5 | 1 | 0 |
| unknot, grade | 10 | 2 | 6 | 1 | 1 | 6 |
| madge, cycles | 10 | 6 | 2 | 2 | 0 | 2 |
| dependency-cruiser, cycles | 10 | 6 | 2 | 1 | 1 | 2 |
| deslop-please, cycles | 10 | 2 | 5 | 3 | 0 | 5 |
| codeint, cycles | 10 | 6 | 2 | 2 | 0 | 2 |
| smackdebt, cycles | 10 | 3 | 4 | 3 | 0 | 4 |

The count of cycles, where a tool with a number gives one too:

| Tool | Pull requests | Better | Same | Worse | Not read | Exactly same |
|---|---:|---:|---:|---:|---:|---:|
| ascore | 10 | 6 | 1 | 3 | 0 | 1 |
| sentrux | 10 | 4 | 2 | 4 | 0 | 2 |
| architect | 10 | 3 | 3 | 4 | 0 | 3 |
| fallow | 10 | 5 | 2 | 3 | 0 | 2 |
| trellis | 10 | 6 | 2 | 1 | 1 | 2 |

Each reference case:

| Case | ascore | sentrux | architect | fallow | trellis | unknot | madge | dependency-cruiser | deslop-please | codeint | smackdebt |
|---|---|---|---|---|---|---|---|---|---|---|---|
| microsoft/TypeScript | not read | worse | same | worse | not read | not read | worse | not read | worse | worse | worse |
| cornerstonejs/cornerstone3D | better | worse | same | better | same | better | better | better | same | better | same |
| KittyCAD/modeling-app | same | same | same | same | same | worse | same | same | same | same | same |
| MetaMask/metamask-extension | better | worse | worse | better | worse | worse | better | better | worse | better | same |
| grafana/grafana | better | better | worse | better | same | better | better | better | better | better | better |
| toeverything/blocksuite | better | worse | worse | better | worse | better | better | better | worse | better | worse |
| n8n-io/n8n | same | same | same | same | same | worse | same | same | same | same | same |
| excalidraw/excalidraw | better | better | worse | same | same | worse | better | better | same | worse | worse |
| xtermjs/xterm.js | better | better | better | better | same | better | better | better | same | better | better |
| microsoft/playwright | better | better | worse | better | same | worse | worse | worse | better | better | better |

## typescript, do the tools agree? Sets A and K

| Tools | Both read | Same way | Both better | Both worse | Both same | Opposite ways | One moved, one stayed |
|---|---:|---:|---:|---:|---:|---:|---:|
| ascore, sentrux | 9 | 6 | 4 | 0 | 2 | 3 | 0 |
| ascore, architect | 9 | 3 | 1 | 0 | 2 | 5 | 1 |
| ascore, fallow | 9 | 8 | 6 | 0 | 2 | 0 | 1 |
| ascore, trellis | 9 | 2 | 0 | 0 | 2 | 2 | 5 |
| ascore, unknot | 9 | 4 | 4 | 0 | 0 | 3 | 2 |
| ascore, madge | 9 | 8 | 6 | 0 | 2 | 1 | 0 |
| ascore, dependency-cruiser | 9 | 8 | 6 | 0 | 2 | 1 | 0 |
| ascore, deslop-please | 9 | 4 | 2 | 0 | 2 | 2 | 3 |
| ascore, codeint | 9 | 8 | 6 | 0 | 2 | 1 | 0 |
| ascore, smackdebt | 9 | 5 | 3 | 0 | 2 | 2 | 2 |
| sentrux, architect | 10 | 5 | 1 | 2 | 2 | 3 | 2 |
| sentrux, fallow | 10 | 6 | 3 | 1 | 2 | 3 | 1 |
| sentrux, trellis | 9 | 4 | 0 | 2 | 2 | 0 | 5 |
| sentrux, unknot | 9 | 3 | 2 | 1 | 0 | 4 | 2 |
| sentrux, madge | 10 | 6 | 3 | 1 | 2 | 4 | 0 |
| sentrux, dependency-cruiser | 9 | 5 | 3 | 0 | 2 | 4 | 0 |
| sentrux, deslop-please | 10 | 7 | 2 | 3 | 2 | 0 | 3 |
| sentrux, codeint | 10 | 6 | 3 | 1 | 2 | 4 | 0 |
| sentrux, smackdebt | 10 | 7 | 3 | 2 | 2 | 1 | 2 |
| architect, fallow | 10 | 3 | 1 | 0 | 2 | 4 | 3 |
| architect, trellis | 9 | 5 | 0 | 2 | 3 | 0 | 4 |
| architect, unknot | 9 | 4 | 1 | 3 | 0 | 2 | 3 |
| architect, madge | 10 | 4 | 1 | 1 | 2 | 4 | 2 |
| architect, dependency-cruiser | 9 | 4 | 1 | 1 | 2 | 4 | 1 |
| architect, deslop-please | 10 | 5 | 0 | 2 | 3 | 2 | 3 |
| architect, codeint | 10 | 4 | 1 | 1 | 2 | 4 | 2 |
| architect, smackdebt | 10 | 6 | 1 | 2 | 3 | 2 | 2 |
| fallow, trellis | 9 | 3 | 0 | 0 | 3 | 2 | 4 |
| fallow, unknot | 9 | 4 | 4 | 0 | 0 | 2 | 3 |
| fallow, madge | 10 | 8 | 5 | 1 | 2 | 1 | 1 |
| fallow, dependency-cruiser | 9 | 7 | 5 | 0 | 2 | 1 | 1 |
| fallow, deslop-please | 10 | 6 | 2 | 1 | 3 | 2 | 2 |
| fallow, codeint | 10 | 9 | 6 | 1 | 2 | 0 | 1 |
| fallow, smackdebt | 10 | 6 | 3 | 1 | 2 | 1 | 3 |
| trellis, unknot | 9 | 1 | 0 | 1 | 0 | 1 | 7 |
| trellis, madge | 9 | 2 | 0 | 0 | 2 | 2 | 5 |
| trellis, dependency-cruiser | 9 | 2 | 0 | 0 | 2 | 2 | 5 |
| trellis, deslop-please | 9 | 7 | 0 | 2 | 5 | 0 | 2 |
| trellis, codeint | 9 | 2 | 0 | 0 | 2 | 2 | 5 |
| trellis, smackdebt | 9 | 4 | 0 | 1 | 3 | 0 | 5 |
| unknot, madge | 9 | 5 | 4 | 1 | 0 | 2 | 2 |
| unknot, dependency-cruiser | 9 | 5 | 4 | 1 | 0 | 2 | 2 |
| unknot, deslop-please | 9 | 2 | 1 | 1 | 0 | 2 | 5 |
| unknot, codeint | 9 | 5 | 4 | 1 | 0 | 2 | 2 |
| unknot, smackdebt | 9 | 3 | 2 | 1 | 0 | 2 | 4 |
| madge, dependency-cruiser | 9 | 9 | 6 | 1 | 2 | 0 | 0 |
| madge, deslop-please | 10 | 4 | 1 | 1 | 2 | 3 | 3 |
| madge, codeint | 10 | 8 | 5 | 1 | 2 | 2 | 0 |
| madge, smackdebt | 10 | 5 | 2 | 1 | 2 | 3 | 2 |
| dependency-cruiser, deslop-please | 9 | 3 | 1 | 0 | 2 | 3 | 3 |
| dependency-cruiser, codeint | 9 | 7 | 5 | 0 | 2 | 2 | 0 |
| dependency-cruiser, smackdebt | 9 | 4 | 2 | 0 | 2 | 3 | 2 |
| deslop-please, codeint | 10 | 5 | 2 | 1 | 2 | 2 | 3 |
| deslop-please, smackdebt | 10 | 7 | 2 | 2 | 3 | 0 | 3 |
| codeint, smackdebt | 10 | 7 | 3 | 2 | 2 | 1 | 2 |
