
## typescript, set A

Left out: 2 with fewer than 20 source files, 0 not fetched.

The tool's number:

| Tool | Pull requests | Better | Same | Worse | Not read | Exactly same |
|---|---:|---:|---:|---:|---:|---:|
| ascore | 43 | 27 | 15 | 0 | 1 | 5 |
| sentrux | 43 | 24 | 17 | 2 | 0 | 8 |
| architect | 43 | 8 | 35 | 0 | 0 | 35 |
| fallow | 43 | 18 | 23 | 1 | 1 | 16 |
| trellis | 43 | 9 | 32 | 2 | 0 | 32 |
| unknot | 43 | 19 | 16 | 4 | 4 | 16 |
| unknot, grade | 43 | 5 | 33 | 1 | 4 | 33 |
| madge, cycles | 43 | 25 | 17 | 0 | 1 | 17 |
| dependency-cruiser, cycles | 43 | 20 | 23 | 0 | 0 | 23 |
| deslop-please, cycles | 43 | 10 | 26 | 0 | 7 | 26 |
| codeint, cycles | 43 | 21 | 18 | 4 | 0 | 18 |
| smackdebt, cycles | 43 | 22 | 18 | 3 | 0 | 18 |

The count of cycles, where a tool with a number gives one too:

| Tool | Pull requests | Better | Same | Worse | Not read | Exactly same |
|---|---:|---:|---:|---:|---:|---:|
| ascore | 43 | 25 | 18 | 0 | 0 | 18 |
| sentrux | 43 | 22 | 19 | 2 | 0 | 19 |
| architect | 43 | 15 | 25 | 3 | 0 | 25 |
| fallow | 43 | 19 | 21 | 2 | 1 | 21 |
| trellis | 43 | 23 | 16 | 4 | 0 | 16 |

## typescript, set C

Left out: 0 with fewer than 20 source files, 0 not fetched.

The tool's number:

| Tool | Pull requests | Better | Same | Worse | Not read | Exactly same |
|---|---:|---:|---:|---:|---:|---:|
| ascore | 22 | 0 | 21 | 0 | 1 | 21 |
| sentrux | 22 | 0 | 22 | 0 | 0 | 22 |
| architect | 22 | 0 | 22 | 0 | 0 | 22 |
| fallow | 22 | 0 | 22 | 0 | 0 | 22 |
| trellis | 22 | 0 | 22 | 0 | 0 | 22 |
| unknot | 22 | 0 | 19 | 0 | 3 | 19 |
| unknot, grade | 22 | 0 | 19 | 0 | 3 | 19 |
| madge, cycles | 22 | 0 | 21 | 0 | 1 | 21 |
| dependency-cruiser, cycles | 22 | 0 | 22 | 0 | 0 | 22 |
| deslop-please, cycles | 22 | 0 | 21 | 0 | 1 | 21 |
| codeint, cycles | 22 | 0 | 22 | 0 | 0 | 22 |
| smackdebt, cycles | 22 | 0 | 22 | 0 | 0 | 22 |

The count of cycles, where a tool with a number gives one too:

| Tool | Pull requests | Better | Same | Worse | Not read | Exactly same |
|---|---:|---:|---:|---:|---:|---:|
| ascore | 22 | 0 | 22 | 0 | 0 | 22 |
| sentrux | 22 | 0 | 22 | 0 | 0 | 22 |
| architect | 22 | 0 | 22 | 0 | 0 | 22 |
| fallow | 22 | 0 | 22 | 0 | 0 | 22 |
| trellis | 22 | 0 | 22 | 0 | 0 | 22 |

## typescript, do the tools agree? Sets A and K

| Tools | Both read | Same way | Both better | Both worse | Both same | Opposite ways | One moved, one stayed |
|---|---:|---:|---:|---:|---:|---:|---:|
| ascore, sentrux | 42 | 30 | 20 | 0 | 10 | 1 | 11 |
| ascore, architect | 42 | 21 | 7 | 0 | 14 | 0 | 21 |
| ascore, fallow | 41 | 31 | 17 | 0 | 14 | 1 | 9 |
| ascore, trellis | 42 | 22 | 8 | 0 | 14 | 2 | 18 |
| ascore, unknot | 39 | 24 | 15 | 0 | 9 | 3 | 12 |
| ascore, madge | 41 | 32 | 21 | 0 | 11 | 0 | 9 |
| ascore, dependency-cruiser | 42 | 29 | 17 | 0 | 12 | 0 | 13 |
| ascore, deslop-please | 35 | 17 | 7 | 0 | 10 | 0 | 18 |
| ascore, codeint | 42 | 32 | 19 | 0 | 13 | 4 | 6 |
| ascore, smackdebt | 42 | 29 | 18 | 0 | 11 | 3 | 10 |
| sentrux, architect | 43 | 25 | 8 | 0 | 17 | 0 | 18 |
| sentrux, fallow | 42 | 26 | 13 | 0 | 13 | 2 | 14 |
| sentrux, trellis | 43 | 23 | 8 | 0 | 15 | 1 | 19 |
| sentrux, unknot | 39 | 27 | 15 | 1 | 11 | 2 | 10 |
| sentrux, madge | 42 | 35 | 21 | 0 | 14 | 1 | 6 |
| sentrux, dependency-cruiser | 43 | 28 | 15 | 0 | 13 | 1 | 14 |
| sentrux, deslop-please | 36 | 23 | 9 | 0 | 14 | 0 | 13 |
| sentrux, codeint | 43 | 33 | 19 | 1 | 13 | 1 | 9 |
| sentrux, smackdebt | 43 | 38 | 22 | 1 | 15 | 0 | 5 |
| architect, fallow | 42 | 24 | 4 | 0 | 20 | 1 | 17 |
| architect, trellis | 43 | 32 | 4 | 0 | 28 | 0 | 11 |
| architect, unknot | 39 | 18 | 4 | 0 | 14 | 0 | 21 |
| architect, madge | 42 | 24 | 7 | 0 | 17 | 0 | 18 |
| architect, dependency-cruiser | 43 | 23 | 4 | 0 | 19 | 0 | 20 |
| architect, deslop-please | 36 | 27 | 4 | 0 | 23 | 0 | 9 |
| architect, codeint | 43 | 22 | 6 | 0 | 16 | 0 | 21 |
| architect, smackdebt | 43 | 24 | 7 | 0 | 17 | 0 | 19 |
| fallow, trellis | 42 | 24 | 5 | 0 | 19 | 2 | 16 |
| fallow, unknot | 38 | 27 | 14 | 0 | 13 | 1 | 10 |
| fallow, madge | 41 | 27 | 14 | 0 | 13 | 1 | 13 |
| fallow, dependency-cruiser | 42 | 32 | 14 | 0 | 18 | 0 | 10 |
| fallow, deslop-please | 35 | 19 | 4 | 0 | 15 | 1 | 15 |
| fallow, codeint | 42 | 31 | 15 | 0 | 16 | 2 | 9 |
| fallow, smackdebt | 42 | 25 | 12 | 0 | 13 | 2 | 15 |
| trellis, unknot | 39 | 19 | 6 | 0 | 13 | 1 | 19 |
| trellis, madge | 42 | 22 | 7 | 0 | 15 | 2 | 18 |
| trellis, dependency-cruiser | 43 | 24 | 5 | 0 | 19 | 2 | 17 |
| trellis, deslop-please | 36 | 25 | 3 | 0 | 22 | 0 | 11 |
| trellis, codeint | 43 | 28 | 9 | 1 | 18 | 1 | 14 |
| trellis, smackdebt | 43 | 26 | 8 | 1 | 17 | 1 | 16 |
| unknot, madge | 38 | 24 | 15 | 0 | 9 | 1 | 13 |
| unknot, dependency-cruiser | 39 | 26 | 13 | 0 | 13 | 1 | 12 |
| unknot, deslop-please | 32 | 15 | 5 | 0 | 10 | 0 | 17 |
| unknot, codeint | 39 | 28 | 14 | 3 | 11 | 0 | 11 |
| unknot, smackdebt | 39 | 27 | 15 | 2 | 10 | 0 | 12 |
| madge, dependency-cruiser | 42 | 33 | 18 | 0 | 15 | 0 | 9 |
| madge, deslop-please | 35 | 21 | 8 | 0 | 13 | 0 | 14 |
| madge, codeint | 42 | 30 | 18 | 0 | 12 | 2 | 10 |
| madge, smackdebt | 42 | 32 | 19 | 0 | 13 | 1 | 9 |
| dependency-cruiser, deslop-please | 36 | 18 | 4 | 0 | 14 | 0 | 18 |
| dependency-cruiser, codeint | 43 | 30 | 15 | 0 | 15 | 2 | 11 |
| dependency-cruiser, smackdebt | 43 | 25 | 13 | 0 | 12 | 1 | 17 |
| deslop-please, codeint | 36 | 18 | 6 | 0 | 12 | 0 | 18 |
| deslop-please, smackdebt | 36 | 24 | 9 | 0 | 15 | 0 | 12 |
| codeint, smackdebt | 43 | 35 | 18 | 3 | 14 | 0 | 8 |

## python, set A

Left out: 4 with fewer than 20 source files, 0 not fetched.

The tool's number:

| Tool | Pull requests | Better | Same | Worse | Not read | Exactly same |
|---|---:|---:|---:|---:|---:|---:|
| ascore | 41 | 18 | 17 | 2 | 4 | 7 |
| sentrux | 41 | 9 | 29 | 3 | 0 | 15 |
| architect | 41 | 0 | 41 | 0 | 0 | 41 |
| archy | 41 | 3 | 24 | 11 | 3 | 3 |
| pyscn | 41 | 4 | 32 | 3 | 2 | 32 |
| deslop-please, cycles | 41 | 10 | 29 | 0 | 2 | 29 |
| codeint, cycles | 41 | 11 | 29 | 1 | 0 | 29 |
| smackdebt, cycles | 41 | 10 | 28 | 3 | 0 | 28 |

The count of cycles, where a tool with a number gives one too:

| Tool | Pull requests | Better | Same | Worse | Not read | Exactly same |
|---|---:|---:|---:|---:|---:|---:|
| ascore | 41 | 6 | 33 | 2 | 0 | 33 |
| sentrux | 41 | 7 | 32 | 2 | 0 | 32 |
| architect | 41 | 0 | 41 | 0 | 0 | 41 |
| archy | 41 | 10 | 25 | 3 | 3 | 25 |
| pyscn | 41 | 2 | 36 | 1 | 2 | 36 |

## python, set C

Left out: 2 with fewer than 20 source files, 0 not fetched.

The tool's number:

| Tool | Pull requests | Better | Same | Worse | Not read | Exactly same |
|---|---:|---:|---:|---:|---:|---:|
| ascore | 20 | 0 | 16 | 0 | 4 | 16 |
| sentrux | 20 | 0 | 20 | 0 | 0 | 20 |
| architect | 20 | 0 | 20 | 0 | 0 | 20 |
| archy | 20 | 0 | 18 | 0 | 2 | 18 |
| pyscn | 20 | 0 | 20 | 0 | 0 | 20 |
| deslop-please, cycles | 20 | 0 | 19 | 0 | 1 | 19 |
| codeint, cycles | 20 | 0 | 20 | 0 | 0 | 20 |
| smackdebt, cycles | 20 | 0 | 20 | 0 | 0 | 20 |

The count of cycles, where a tool with a number gives one too:

| Tool | Pull requests | Better | Same | Worse | Not read | Exactly same |
|---|---:|---:|---:|---:|---:|---:|
| ascore | 20 | 0 | 20 | 0 | 0 | 20 |
| sentrux | 20 | 0 | 20 | 0 | 0 | 20 |
| architect | 20 | 0 | 20 | 0 | 0 | 20 |
| archy | 20 | 0 | 18 | 0 | 2 | 18 |
| pyscn | 20 | 0 | 20 | 0 | 0 | 20 |

## python, do the tools agree? Sets A and K

| Tools | Both read | Same way | Both better | Both worse | Both same | Opposite ways | One moved, one stayed |
|---|---:|---:|---:|---:|---:|---:|---:|
| ascore, sentrux | 37 | 25 | 8 | 1 | 16 | 1 | 11 |
| ascore, architect | 37 | 17 | 0 | 0 | 17 | 0 | 20 |
| ascore, archy | 34 | 14 | 3 | 0 | 11 | 7 | 13 |
| ascore, pyscn | 35 | 17 | 2 | 1 | 14 | 2 | 16 |
| ascore, deslop-please | 36 | 21 | 7 | 0 | 14 | 0 | 15 |
| ascore, codeint | 37 | 27 | 10 | 1 | 16 | 0 | 10 |
| ascore, smackdebt | 37 | 22 | 7 | 1 | 14 | 1 | 14 |
| sentrux, architect | 41 | 29 | 0 | 0 | 29 | 0 | 12 |
| sentrux, archy | 38 | 22 | 1 | 1 | 20 | 6 | 10 |
| sentrux, pyscn | 39 | 25 | 1 | 1 | 23 | 1 | 13 |
| sentrux, deslop-please | 39 | 31 | 6 | 0 | 25 | 0 | 8 |
| sentrux, codeint | 41 | 33 | 7 | 1 | 25 | 0 | 8 |
| sentrux, smackdebt | 41 | 33 | 6 | 2 | 25 | 1 | 7 |
| architect, archy | 38 | 24 | 0 | 0 | 24 | 0 | 14 |
| architect, pyscn | 39 | 32 | 0 | 0 | 32 | 0 | 7 |
| architect, deslop-please | 39 | 29 | 0 | 0 | 29 | 0 | 10 |
| architect, codeint | 41 | 29 | 0 | 0 | 29 | 0 | 12 |
| architect, smackdebt | 41 | 28 | 0 | 0 | 28 | 0 | 13 |
| archy, pyscn | 37 | 21 | 1 | 1 | 19 | 1 | 15 |
| archy, deslop-please | 36 | 24 | 3 | 0 | 21 | 5 | 7 |
| archy, codeint | 38 | 24 | 3 | 0 | 21 | 5 | 9 |
| archy, smackdebt | 38 | 25 | 2 | 2 | 21 | 5 | 8 |
| pyscn, deslop-please | 37 | 23 | 1 | 0 | 22 | 1 | 13 |
| pyscn, codeint | 39 | 25 | 2 | 0 | 23 | 1 | 13 |
| pyscn, smackdebt | 39 | 22 | 1 | 0 | 21 | 1 | 16 |
| deslop-please, codeint | 39 | 31 | 7 | 0 | 24 | 0 | 8 |
| deslop-please, smackdebt | 39 | 31 | 7 | 0 | 24 | 0 | 8 |
| codeint, smackdebt | 41 | 35 | 8 | 1 | 26 | 1 | 5 |

## rust, set A

Left out: 1 with fewer than 20 source files, 0 not fetched.

The tool's number:

| Tool | Pull requests | Better | Same | Worse | Not read | Exactly same |
|---|---:|---:|---:|---:|---:|---:|
| ascore | 44 | 23 | 20 | 0 | 1 | 3 |
| sentrux | 44 | 11 | 28 | 5 | 0 | 9 |
| architect | 44 | 2 | 37 | 4 | 1 | 37 |
| deslop-please, cycles | 44 | 22 | 16 | 3 | 3 | 16 |
| codeint, cycles | 44 | 12 | 26 | 6 | 0 | 26 |
| smackdebt, cycles | 44 | 18 | 18 | 8 | 0 | 18 |

The count of cycles, where a tool with a number gives one too:

| Tool | Pull requests | Better | Same | Worse | Not read | Exactly same |
|---|---:|---:|---:|---:|---:|---:|
| ascore | 44 | 34 | 6 | 4 | 0 | 6 |
| sentrux | 44 | 7 | 34 | 3 | 0 | 34 |
| architect | 44 | 0 | 43 | 0 | 1 | 43 |

## rust, set C

Left out: 3 with fewer than 20 source files, 0 not fetched.

The tool's number:

| Tool | Pull requests | Better | Same | Worse | Not read | Exactly same |
|---|---:|---:|---:|---:|---:|---:|
| ascore | 19 | 0 | 18 | 0 | 1 | 18 |
| sentrux | 19 | 0 | 19 | 0 | 0 | 19 |
| architect | 19 | 0 | 19 | 0 | 0 | 19 |
| deslop-please, cycles | 19 | 0 | 19 | 0 | 0 | 19 |
| codeint, cycles | 19 | 0 | 19 | 0 | 0 | 19 |
| smackdebt, cycles | 19 | 0 | 19 | 0 | 0 | 19 |

The count of cycles, where a tool with a number gives one too:

| Tool | Pull requests | Better | Same | Worse | Not read | Exactly same |
|---|---:|---:|---:|---:|---:|---:|
| ascore | 19 | 0 | 19 | 0 | 0 | 19 |
| sentrux | 19 | 0 | 19 | 0 | 0 | 19 |
| architect | 19 | 0 | 19 | 0 | 0 | 19 |

## rust, do the tools agree? Sets A and K

| Tools | Both read | Same way | Both better | Both worse | Both same | Opposite ways | One moved, one stayed |
|---|---:|---:|---:|---:|---:|---:|---:|
| ascore, sentrux | 43 | 26 | 9 | 0 | 17 | 4 | 13 |
| ascore, architect | 42 | 20 | 2 | 0 | 18 | 3 | 19 |
| ascore, deslop-please | 40 | 27 | 14 | 0 | 13 | 3 | 10 |
| ascore, codeint | 43 | 27 | 11 | 0 | 16 | 2 | 14 |
| ascore, smackdebt | 43 | 26 | 14 | 0 | 12 | 3 | 14 |
| sentrux, architect | 43 | 25 | 0 | 0 | 25 | 4 | 14 |
| sentrux, deslop-please | 41 | 21 | 8 | 0 | 13 | 2 | 18 |
| sentrux, codeint | 44 | 24 | 5 | 1 | 18 | 2 | 18 |
| sentrux, smackdebt | 44 | 21 | 7 | 1 | 13 | 3 | 20 |
| architect, deslop-please | 40 | 15 | 0 | 1 | 14 | 1 | 24 |
| architect, codeint | 43 | 22 | 0 | 0 | 22 | 3 | 18 |
| architect, smackdebt | 43 | 16 | 0 | 0 | 16 | 4 | 23 |
| deslop-please, codeint | 41 | 21 | 9 | 1 | 11 | 1 | 19 |
| deslop-please, smackdebt | 41 | 24 | 14 | 1 | 9 | 2 | 15 |
| codeint, smackdebt | 44 | 32 | 11 | 5 | 16 | 0 | 12 |
