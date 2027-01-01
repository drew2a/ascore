# Each part of the score beside plain counts: results

Written by `analyze.py`; the terms are defined in `protocol.md`.

How many pull requests were measured and how many were skipped; `skipped.tsv` gives the reasons.

| Language | Set | Measured | Skipped |
| --- | --- | --- | --- |
| TypeScript | A | 35 | 0 |
| TypeScript | B | 24 | 0 |
| TypeScript | C | 23 | 0 |
| Python | A | 59 | 0 |
| Python | C | 25 | 0 |
| Rust | A | 90 | 2 |
| Rust | C | 32 | 0 |
| Go | A | 86 | 0 |
| Go | C | 43 | 0 |

## The verdicts

The verdict for each part on each set of clean-ups against the controls of its language.

| Part | TypeScript A | TypeScript B | Python A | Rust A | Go A |
| --- | --- | --- | --- | --- | --- |
| `acyclicity` | beats the counts | does not beat the counts | beats the counts | beats the counts | does not beat the counts |
| `modularity` | does not beat the counts | does not beat the counts | does not beat the counts | does not beat the counts | does not beat the counts |
| `coupling` | does not beat the counts | does not beat the counts | does not beat the counts | does not beat the counts | does not beat the counts |
| `fan_out` | does not beat the counts | does not beat the counts | does not beat the counts | does not beat the counts | does not beat the counts |
| `depth` | does not beat the counts | does not beat the counts | the set cannot tell | does not beat the counts | does not beat the counts |
| `main_sequence` | does not beat the counts | does not beat the counts | does not beat the counts | does not beat the counts | does not beat the counts |
| `boundaries` | the set cannot tell | the set cannot tell | the set cannot tell | the set cannot tell | the set cannot tell |
| `dead_code` | the set cannot tell | the set cannot tell | the set cannot tell | the set cannot tell | the set cannot tell |

## Direction, separation and gain (items 1 to 4)

### TypeScript A against C

How each measure changed in the 35 clean-ups and the 23 controls, and how well the change tells them apart; beside a count stands the direction that suits it.

| Measure | Clean-ups: raised / same / lowered | Controls: raised / same / lowered | Separation | Gain over the counts, 95 % interval | Clean-ups that moved it and raised it | Verdict |
| --- | --- | --- | --- | --- | --- | --- |
| `acyclicity` | 25 / 8 / 2 | 0 / 23 / 0 | 0.829 | +0.114 [+0.043, +0.186] | 25 of 27 (93%) | beats the counts |
| `modularity` | 7 / 14 / 14 | 0 / 23 / 0 | 0.400 | -0.314 [-0.486, -0.143] | 7 of 21 (33%) | does not beat the counts |
| `coupling` | 20 / 10 / 5 | 0 / 23 / 0 | 0.714 | +0.000 [-0.143, +0.114] | 20 of 25 (80%) | does not beat the counts |
| `fan_out` | 17 / 13 / 5 | 0 / 23 / 0 | 0.671 | -0.043 [-0.157, +0.043] | 17 of 22 (77%) | does not beat the counts |
| `depth` | 12 / 18 / 5 | 0 / 23 / 0 | 0.600 | -0.114 [-0.243, +0.000] | 12 of 17 (71%) | does not beat the counts |
| `main_sequence` | 11 / 12 / 12 | 0 / 23 / 0 | 0.486 | -0.229 [-0.386, -0.100] | 11 of 23 (48%) | does not beat the counts |
| `boundaries` | not measured |  |  |  |  | the set cannot tell |
| `dead_code` | not measured |  |  |  |  | the set cannot tell |
| score | 26 / 8 / 1 | 0 / 22 / 0 | 0.857 | +0.143 [+0.043, +0.243] | 26 of 27 (96%) |  |
| files | 17 / 16 / 2 | 0 / 23 / 0 | 0.714 (more) |  | 17 of 19 (89%) |  |
| edges | 15 / 16 / 4 | 0 / 23 / 0 | 0.657 (more) |  | 15 of 19 (79%) |  |

### TypeScript B against C

How each measure changed in the 24 clean-ups and the 23 controls, and how well the change tells them apart; beside a count stands the direction that suits it.

| Measure | Clean-ups: raised / same / lowered | Controls: raised / same / lowered | Separation | Gain over the counts, 95 % interval | Clean-ups that moved it and raised it | Verdict |
| --- | --- | --- | --- | --- | --- | --- |
| `acyclicity` | 16 / 5 / 3 | 0 / 23 / 0 | 0.771 | -0.167 [-0.333, -0.042] | 16 of 19 (84%) | does not beat the counts |
| `modularity` | 15 / 1 / 8 | 0 / 23 / 0 | 0.646 | -0.292 [-0.500, -0.104] | 15 of 23 (65%) | does not beat the counts |
| `coupling` | 14 / 1 / 9 | 0 / 23 / 0 | 0.604 | -0.333 [-0.562, -0.125] | 14 of 23 (61%) | does not beat the counts |
| `fan_out` | 17 / 3 / 4 | 0 / 23 / 0 | 0.771 | -0.167 [-0.333, -0.042] | 17 of 21 (81%) | does not beat the counts |
| `depth` | 14 / 9 / 1 | 0 / 23 / 0 | 0.771 | -0.167 [-0.292, -0.062] | 14 of 15 (93%) | does not beat the counts |
| `main_sequence` | 13 / 2 / 9 | 0 / 23 / 0 | 0.583 | -0.354 [-0.562, -0.167] | 13 of 22 (59%) | does not beat the counts |
| `boundaries` | not measured |  |  |  |  | the set cannot tell |
| `dead_code` | not measured |  |  |  |  | the set cannot tell |
| score | 20 / 1 / 3 | 0 / 22 / 0 | 0.854 | -0.083 [-0.250, +0.042] | 20 of 23 (87%) |  |
| files | 21 / 3 / 0 | 0 / 23 / 0 | 0.938 (more) |  | 21 of 21 (100%) |  |
| edges | 21 / 1 / 2 | 0 / 23 / 0 | 0.896 (more) |  | 21 of 23 (91%) |  |

### Python A against C

How each measure changed in the 59 clean-ups and the 25 controls, and how well the change tells them apart; beside a count stands the direction that suits it.

| Measure | Clean-ups: raised / same / lowered | Controls: raised / same / lowered | Separation | Gain over the counts, 95 % interval | Clean-ups that moved it and raised it | Verdict |
| --- | --- | --- | --- | --- | --- | --- |
| `acyclicity` | 40 / 14 / 5 | 0 / 25 / 0 | 0.797 | +0.136 [+0.025, +0.229] | 40 of 45 (89%) | beats the counts |
| `modularity` | 29 / 13 / 17 | 0 / 25 / 0 | 0.602 | -0.059 [-0.169, +0.042] | 29 of 46 (63%) | does not beat the counts |
| `coupling` | 31 / 23 / 5 | 0 / 25 / 0 | 0.720 | +0.059 [-0.051, +0.161] | 31 of 36 (86%) | does not beat the counts |
| `fan_out` | 20 / 25 / 14 | 0 / 25 / 0 | 0.551 | -0.110 [-0.220, -0.017] | 20 of 34 (59%) | does not beat the counts |
| `depth` | 4 / 52 / 3 | 0 / 25 / 0 | 0.508 | -0.153 [-0.220, -0.093] | 4 of 7 (57%) | the set cannot tell |
| `main_sequence` | 18 / 18 / 23 | 0 / 25 / 0 | 0.458 | -0.203 [-0.339, -0.076] | 18 of 41 (44%) | does not beat the counts |
| `boundaries` | not measured |  |  |  |  | the set cannot tell |
| `dead_code` | not measured |  |  |  |  | the set cannot tell |
| score | 42 / 9 / 5 | 0 / 25 / 0 | 0.830 | +0.170 [+0.054, +0.277] | 42 of 47 (89%) |  |
| files | 21 / 36 / 2 | 0 / 25 / 0 | 0.661 (more) |  | 21 of 23 (91%) |  |
| edges | 23 / 16 / 20 | 0 / 25 / 0 | 0.525 (more) |  | 23 of 43 (53%) |  |

### Rust A against C

How each measure changed in the 90 clean-ups and the 32 controls, and how well the change tells them apart; beside a count stands the direction that suits it.

| Measure | Clean-ups: raised / same / lowered | Controls: raised / same / lowered | Separation | Gain over the counts, 95 % interval | Clean-ups that moved it and raised it | Verdict |
| --- | --- | --- | --- | --- | --- | --- |
| `acyclicity` | 77 / 9 / 4 | 2 / 29 / 1 | 0.900 | +0.080 [+0.005, +0.154] | 77 of 81 (95%) | beats the counts |
| `modularity` | 36 / 3 / 50 | 2 / 28 / 2 | 0.424 | -0.400 [-0.509, -0.287] | 36 of 86 (42%) | does not beat the counts |
| `coupling` | 77 / 5 / 8 | 1 / 29 / 2 | 0.879 | +0.059 [-0.021, +0.139] | 77 of 85 (91%) | does not beat the counts |
| `fan_out` | 37 / 9 / 44 | 2 / 29 / 1 | 0.465 | -0.355 [-0.459, -0.253] | 37 of 81 (46%) | does not beat the counts |
| `depth` | 23 / 52 / 15 | 0 / 32 / 0 | 0.544 | -0.276 [-0.356, -0.187] | 23 of 38 (61%) | does not beat the counts |
| `main_sequence` | 47 / 7 / 35 | 3 / 28 / 1 | 0.554 | -0.270 [-0.397, -0.143] | 47 of 82 (57%) | does not beat the counts |
| `boundaries` | not measured |  |  |  |  | the set cannot tell |
| `dead_code` | not measured |  |  |  |  | the set cannot tell |
| score | 74 / 7 / 6 | 2 / 28 / 2 | 0.889 | +0.069 [-0.006, +0.145] | 74 of 80 (92%) |  |
| files | 63 / 25 / 2 | 2 / 29 / 1 | 0.820 (more) |  | 63 of 65 (97%) |  |
| edges | 60 / 7 / 23 | 3 / 28 / 1 | 0.696 (more) |  | 60 of 83 (72%) |  |

### Go A against C

How each measure changed in the 86 clean-ups and the 43 controls, and how well the change tells them apart; beside a count stands the direction that suits it.

| Measure | Clean-ups: raised / same / lowered | Controls: raised / same / lowered | Separation | Gain over the counts, 95 % interval | Clean-ups that moved it and raised it | Verdict |
| --- | --- | --- | --- | --- | --- | --- |
| `acyclicity` | 10 / 76 / 0 | 0 / 43 / 0 | 0.558 | -0.116 [-0.180, -0.058] | 10 of 10 (100%) | does not beat the counts |
| `modularity` | 32 / 18 / 36 | 0 / 43 / 0 | 0.477 | -0.198 [-0.302, -0.099] | 32 of 68 (47%) | does not beat the counts |
| `coupling` | 50 / 16 / 20 | 0 / 43 / 0 | 0.674 | +0.000 [-0.110, +0.105] | 50 of 70 (71%) | does not beat the counts |
| `fan_out` | 18 / 47 / 21 | 0 / 43 / 0 | 0.483 | -0.192 [-0.285, -0.110] | 18 of 39 (46%) | does not beat the counts |
| `depth` | 24 / 56 / 6 | 0 / 43 / 0 | 0.605 | -0.070 [-0.140, -0.006] | 24 of 30 (80%) | does not beat the counts |
| `main_sequence` | 37 / 9 / 40 | 0 / 43 / 0 | 0.483 | -0.192 [-0.320, -0.076] | 37 of 77 (48%) | does not beat the counts |
| `boundaries` | not measured |  |  |  |  | the set cannot tell |
| `dead_code` | not measured |  |  |  |  | the set cannot tell |
| score | 42 / 17 / 25 | 0 / 42 / 0 | 0.601 | -0.077 [-0.179, +0.024] | 42 of 67 (63%) |  |
| files | 31 / 54 / 1 | 0 / 43 / 0 | 0.674 (more) |  | 31 of 32 (97%) |  |
| edges | 41 / 27 / 18 | 0 / 43 / 0 | 0.634 (more) |  | 41 of 59 (69%) |  |

## How the parts move together (item 5)

Rank correlation of the changes of two parts over the pull requests that moved at least one of them, their number in brackets.

|  | `acyclicity` | `modularity` | `coupling` | `fan_out` | `depth` | `main_sequence` | `boundaries` | `dead_code` |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `acyclicity` |  | -0.11 (264) | +0.42 (258) | -0.03 (236) | -0.37 (214) | -0.01 (272) | not measured | not measured |
| `modularity` |  |  | +0.04 (262) | +0.21 (251) | +0.10 (252) | +0.05 (265) | not measured | not measured |
| `coupling` |  |  |  | -0.06 (256) | -0.10 (242) | +0.08 (264) | not measured | not measured |
| `fan_out` |  |  |  |  | +0.04 (212) | +0.03 (262) | not measured | not measured |
| `depth` |  |  |  |  |  | +0.01 (251) | not measured | not measured |
| `main_sequence` |  |  |  |  |  |  | not measured | not measured |
| `boundaries` |  |  |  |  |  |  |  | not measured |

## How the levels go together (item 6)

Rank correlation of the levels of two parts over the trees before the pull request, the number of trees in brackets.

|  | `acyclicity` | `modularity` | `coupling` | `fan_out` | `depth` | `main_sequence` | `boundaries` | `dead_code` |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `acyclicity` |  | -0.29 (416) | +0.44 (417) | +0.08 (417) | -0.19 (417) | -0.15 (416) | not measured | not measured |
| `modularity` |  |  | +0.44 (416) | -0.07 (416) | -0.14 (416) | +0.41 (416) | not measured | not measured |
| `coupling` |  |  |  | -0.12 (417) | -0.19 (417) | +0.24 (416) | not measured | not measured |
| `fan_out` |  |  |  |  | +0.35 (417) | +0.15 (416) | not measured | not measured |
| `depth` |  |  |  |  |  | -0.02 (416) | not measured | not measured |
| `main_sequence` |  |  |  |  |  |  | not measured | not measured |
| `boundaries` |  |  |  |  |  |  |  | not measured |

Rank correlation of the level of each part with the size of the tree before the pull request.

|  | files | edges | edges per file |
| --- | --- | --- | --- |
| `acyclicity` | -0.22 (417) | -0.26 (417) | -0.32 (417) |
| `modularity` | +0.53 (416) | +0.43 (416) | -0.11 (416) |
| `coupling` | +0.39 (417) | +0.26 (417) | -0.27 (417) |
| `fan_out` | -0.53 (417) | -0.61 (417) | -0.57 (417) |
| `depth` | -0.44 (417) | -0.49 (417) | -0.40 (417) |
| `main_sequence` | +0.39 (416) | +0.30 (416) | -0.18 (416) |
| `boundaries` | not measured | not measured | not measured |
| `dead_code` | not measured | not measured | not measured |

## The budget of `fan_out` (item 7)

Computed from the edges with a budget of 15, the part gives the reported number to five decimal places on all 834 trees.

### TypeScript A against C

The same columns as above for `fan_out` with each budget of imports per file.

| Measure | Clean-ups: raised / same / lowered | Controls: raised / same / lowered | Separation | Gain over the counts, 95 % interval | Clean-ups that moved it and raised it |
| --- | --- | --- | --- | --- | --- |
| budget 5 | 12 / 14 / 9 | 0 / 23 / 0 | 0.543 | -0.171 [-0.314, -0.043] | 12 of 21 (57%) |
| budget 8 | 14 / 14 / 7 | 0 / 23 / 0 | 0.600 | -0.114 [-0.243, +0.000] | 14 of 21 (67%) |
| budget 10 | 14 / 14 / 7 | 0 / 23 / 0 | 0.600 | -0.114 [-0.229, +0.000] | 14 of 21 (67%) |
| budget 15 | 17 / 13 / 5 | 0 / 23 / 0 | 0.671 | -0.043 [-0.157, +0.043] | 17 of 22 (77%) |
| budget 20 | 15 / 16 / 4 | 0 / 23 / 0 | 0.657 | -0.057 [-0.171, +0.029] | 15 of 19 (79%) |
| budget 30 | 11 / 19 / 5 | 0 / 23 / 0 | 0.586 | -0.129 [-0.257, -0.029] | 11 of 16 (69%) |

### TypeScript B against C

The same columns as above for `fan_out` with each budget of imports per file.

| Measure | Clean-ups: raised / same / lowered | Controls: raised / same / lowered | Separation | Gain over the counts, 95 % interval | Clean-ups that moved it and raised it |
| --- | --- | --- | --- | --- | --- |
| budget 5 | 15 / 1 / 8 | 0 / 23 / 0 | 0.646 | -0.292 [-0.500, -0.124] | 15 of 23 (65%) |
| budget 8 | 15 / 1 / 8 | 0 / 23 / 0 | 0.646 | -0.292 [-0.500, -0.104] | 15 of 23 (65%) |
| budget 10 | 17 / 1 / 6 | 0 / 23 / 0 | 0.729 | -0.208 [-0.417, -0.042] | 17 of 23 (74%) |
| budget 15 | 17 / 3 / 4 | 0 / 23 / 0 | 0.771 | -0.167 [-0.333, -0.042] | 17 of 21 (81%) |
| budget 20 | 16 / 4 / 4 | 0 / 23 / 0 | 0.750 | -0.188 [-0.333, -0.062] | 16 of 20 (80%) |
| budget 30 | 15 / 4 / 5 | 0 / 23 / 0 | 0.708 | -0.229 [-0.375, -0.104] | 15 of 20 (75%) |

### Python A against C

The same columns as above for `fan_out` with each budget of imports per file.

| Measure | Clean-ups: raised / same / lowered | Controls: raised / same / lowered | Separation | Gain over the counts, 95 % interval | Clean-ups that moved it and raised it |
| --- | --- | --- | --- | --- | --- |
| budget 5 | 25 / 17 / 17 | 0 / 25 / 0 | 0.568 | -0.093 [-0.220, +0.025] | 25 of 42 (60%) |
| budget 8 | 21 / 20 / 18 | 0 / 25 / 0 | 0.525 | -0.136 [-0.254, -0.034] | 21 of 39 (54%) |
| budget 10 | 20 / 22 / 17 | 0 / 25 / 0 | 0.525 | -0.136 [-0.246, -0.034] | 20 of 37 (54%) |
| budget 15 | 20 / 25 / 14 | 0 / 25 / 0 | 0.551 | -0.110 [-0.220, -0.017] | 20 of 34 (59%) |
| budget 20 | 17 / 27 / 15 | 0 / 25 / 0 | 0.517 | -0.144 [-0.246, -0.051] | 17 of 32 (53%) |
| budget 30 | 14 / 35 / 10 | 0 / 25 / 0 | 0.534 | -0.127 [-0.203, -0.051] | 14 of 24 (58%) |

### Rust A against C

The same columns as above for `fan_out` with each budget of imports per file.

| Measure | Clean-ups: raised / same / lowered | Controls: raised / same / lowered | Separation | Gain over the counts, 95 % interval | Clean-ups that moved it and raised it |
| --- | --- | --- | --- | --- | --- |
| budget 5 | 39 / 5 / 46 | 1 / 29 / 2 | 0.462 | -0.358 [-0.475, -0.236] | 39 of 85 (46%) |
| budget 8 | 35 / 6 / 49 | 1 / 29 / 2 | 0.429 | -0.391 [-0.505, -0.274] | 35 of 84 (42%) |
| budget 10 | 37 / 6 / 47 | 2 / 29 / 1 | 0.448 | -0.372 [-0.482, -0.260] | 37 of 84 (44%) |
| budget 15 | 37 / 9 / 44 | 2 / 29 / 1 | 0.465 | -0.355 [-0.459, -0.253] | 37 of 81 (46%) |
| budget 20 | 36 / 16 / 38 | 3 / 29 / 0 | 0.473 | -0.347 [-0.441, -0.251] | 36 of 74 (49%) |
| budget 30 | 30 / 35 / 25 | 2 / 30 / 0 | 0.508 | -0.312 [-0.399, -0.224] | 30 of 55 (55%) |

### Go A against C

The same columns as above for `fan_out` with each budget of imports per file.

| Measure | Clean-ups: raised / same / lowered | Controls: raised / same / lowered | Separation | Gain over the counts, 95 % interval | Clean-ups that moved it and raised it |
| --- | --- | --- | --- | --- | --- |
| budget 5 | 27 / 27 / 32 | 0 / 43 / 0 | 0.471 | -0.203 [-0.320, -0.099] | 27 of 59 (46%) |
| budget 8 | 23 / 32 / 31 | 0 / 43 / 0 | 0.453 | -0.221 [-0.337, -0.110] | 23 of 54 (43%) |
| budget 10 | 24 / 36 / 26 | 0 / 43 / 0 | 0.488 | -0.186 [-0.291, -0.093] | 24 of 50 (48%) |
| budget 15 | 18 / 47 / 21 | 0 / 43 / 0 | 0.483 | -0.192 [-0.285, -0.110] | 18 of 39 (46%) |
| budget 20 | 16 / 49 / 21 | 0 / 43 / 0 | 0.471 | -0.203 [-0.297, -0.122] | 16 of 37 (43%) |
| budget 30 | 12 / 55 / 19 | 0 / 43 / 0 | 0.459 | -0.215 [-0.302, -0.140] | 12 of 31 (39%) |
