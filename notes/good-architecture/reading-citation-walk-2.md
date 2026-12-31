# Papers from the citation-graph walk, part 2

Grades: design / level. Where several reasons apply, the level is lowered one step in total and all reasons are named. "Read" says how much was reached.

## Entries

**1. Can Refactoring Cyclic Dependent Components Reduce Defect-Proneness?** Oyetoyan, Cruzes, Conradi. ICSM 2013.
Claim: cycle size tracks defect-proneness; refactoring is proposed, not tested. Evidence: Eclipse, ActiveMQ; Spearman of a cyclic subgraph's nodes/edges with its count of defect-prone classes or packages 0.73–0.89. About 65% of defect-prone classes are cyclic; cyclic classes are about 44% (six applications). Inputs: code, issue tracker. Size: not controlled.
**CASE / C** (no size control; outcome partly inside the measure: more nodes, more defective nodes). Full text (thesis copy).

**2. Dependency cycles in software systems (PhD thesis).** Oyetoyan. NTNU 2015.
Adds: transitions across releases in four systems. Components moving from in-cycle to out-of-cycle: Eclipse 0.35%, a commercial system 0.59%, ActiveMQ 0, CXF 0. Staying cyclic meant a higher rate of becoming defective in three of four. Cyclic classes mostly changed *less* than others; their dependents changed more. The effect of breaking cycles "could not" be answered. Inputs: code, tracker. Size: not controlled.
**CASE / C** (no size control). Full text, selected parts.

**3. Linking Cyclicality and Product Quality.** Sosa, Mihm, Browning. M&SOM 2013.
Claim: cyclicality matters as much as fan-out. Evidence: 17 Apache Java applications, 111 releases, 28,394 observations. In-cycle classes: 58.3% more defects; matched sample 79.7% more (0.318 vs 0.177). One SD of fan-out: 35.3% more. Larger, more central and cross-module cycles are worse. Propagation cost had a *negative* coefficient. Inputs: compiled and source code, tracker, version history. Size: controlled.
**MULTI / B**. Full text.

**4. Untangling Patterns of Two-Class Dependency Cycles.** Feng, Liu, Ji, Ma, Liang. EMSE 2024.
Claim: developers break two-class cycles in five recurring ways. Evidence: 38 projects; 587 successful, 69 unsuccessful cases (10.5%). Removing unused or deprecated code 40.0%, moving code to a third class 23.4%, between the two 14.8%, shortening call chains 12.1%. The preprint says these cover 91.3% in one place and 94.8% in another. No defect or effort outcome. Inputs: history, source, manual reading. Size: not applicable.
**MULTI / B**. Full text (arXiv v3).

**5. M-score.** Pisch, Cai, Kazman, Lefever, Fang. ESEM 2024.
Claim: a modularity score from the dependency graph is steadier than Decoupling Level and tracks maintainability. Evidence: 37 projects, 1,220 releases. Spearman with six history measures (commit and committer overlap) −0.44 to −0.53. Isolated files move M-score 0.97% on average, DL 5.42%. Inputs: source; history only for validation. Size: not controlled in the correlations.
**MULTI / C** (no size control; authors' own metric). Full text.

**6a. Architectural impact of possible dependencies in Python.** Jin, Cai, Kazman and others. ASE 2020.
Claim: dynamic typing hides dependencies and makes modularity scores look too good. Evidence: 105 projects; possible dependencies are "at least 27.93%" of file-level dependencies; files involved take about 32% more maintenance effort. Inputs: source, type inference, history. Size: unknown.
**MULTI / C** (the authors' own tool chain and metrics). Abstract excerpts only.

**6b. Possible Dependencies and Architecture-Level Maintainability.** Jin, Zhong, Cai, Kazman, Liu. IEEE TSE 2022.
Evidence: 499 Python projects. 20.47% of file dependencies exist only as possible ones. Adding them: Decoupling Level 87.23% to 80.51%, propagation cost 9.96% to 16.16%; correlation with history measures improves about 16–17%; involved files cost about 30% more. Type inference correct 1,184 of 1,217 cases (8 projects, execution traces). Inputs: source, history. Size: not controlled.
**MULTI / C** (no size control; authors' tools). Full text.

**7. Revisiting Dependency Network Metrics in Defect Prediction.** Gong, Rajbahadur, Hassan, Jiang. TSE (arXiv 2022).
Claim: graph metrics help in 5 of 9 prediction scenarios, sometimes only marginally. Evidence: 9 projects, 30 versions; call and data dependency graphs. Graph plus code metrics won within-project; effort-aware graph models beat code models on at least 21 of 30 datasets; defect counts across projects favoured code metrics. Inputs: source, tracker. Size: line counts are among the code metrics (collinearity filtering may drop some).
**CASE / B**. Full text.

**8. Dependence clusters for effort-aware fault prediction.** Yang, Harman, Krinke, Islam, Binkley, Zhou, Xu. ASE 2016.
Claim: functions in mutual-dependence clusters are more fault-prone. Evidence: 5 C systems (49–557 KSLOC); odds ratios 1.1–4.4 (GIMP not significant). Splitting models by cluster membership, over a baseline with size, complexity, process and network metrics, raised cost-effectiveness from 0.130 to 0.183. Inputs: source (dependence graph), fix history. Size: controlled only in that last test.
**CASE / C** (no size control for the association). Full text.

**9. Dependency Neighborhoods and Failures.** Zimmermann, Nagappan, Herzig, Premraj, Williams. ICST 2011.
Claim: properties of a component's neighbours relate to its failures, differently per project. Evidence: Windows Vista and Eclipse (2.0, 2.1, 3.0); compares medians. Depending on complex code went with fewer failures in Vista, more in Eclipse. No effect sizes used here. Inputs: dependencies, churn, code metrics, coverage, organisation data, failures. Size: not controlled.
**CASE / C** (no size control). Full text.

**10. Multiple Dependency Structures and Defects.** Cui, Liu, Cai, Zheng and others. ICSE 2019.
Claim: syntactic, history and semantic structures see different defective files; combine them. Evidence: 117 Apache projects, 101,364 bug reports. Structures are 8–24% similar. Syntactic: recall 98.5%, precision 41.9%; history: 17.7% and 73.9%. Inputs: source, history, tracker. Size: not controlled.
**MULTI / C** (no size control; history structure and bug outcome come from the same commits). Full text.

**11. Architecture Coupling and Software Vulnerabilities.** Lagerström, Baldwin, MacCormack, Sturtevant, Doolan. ESSoS 2017 (HBS working paper 17-078).
Claim: coupling correlates with vulnerabilities; coupling types cannot be told apart. Evidence: Chromium, 16,268 C files, 290 vulnerable. Almost 70% of vulnerable files are in the largest cycle (44% of files). With churn and comment ratio, cycle membership stays significant (logit 0.568); Nagelkerke R² about 0.20. Inputs: source, history, tracker. Size: SLOC left out as collinear with churn.
**CASE / C** (one system; no size control; tool-vendor co-authors). Full text (working paper).

**12. Component Modularity and Design Evolution.** MacCormack, Rusnak, Baldwin. HBS working paper 08-038, 2007.
Claim: tightly coupled files are harder to kill, maintain and augment. Evidence: one commercial product, six releases; e.g. predicted survival 42.1% vs 80.0% (low vs high visibility) in the first transition. "Maintain" means unexplained new dependencies, not effort or defects. Inputs: source of successive releases. Size: no file-size control seen.
**CASE / C** (one system; no size control; maintenance outcome is itself graph change). Full text, main parts.

**13a. Modular Architectures Make You Agile in the Long Run.** Sturtevant. IEEE Software column, 2018 (not 2017).
Claim: lasting agility needs a modular product architecture; dependency matrices show erosion and support refactor-or-rewrite decisions. Evidence: experience and examples; no study. Inputs: source. Size: not applicable.
**ARG / C**. Search excerpts only.

**13b. Building the Agile Enterprise.** MacCormack, Lagerström, Dreyfus, Baldwin. HBS working paper 15-060, 2015.
Claim: coupling predicts the cost of changing applications. Evidence: one pharmaceutical firm, 407 components, 1,157 dependencies; regression on 77 applications. Core (largest cycle) membership +0.91 on the cost scale; adjusted R² 0.19 to 0.25. Inputs: architecture data, owner surveys for cost. Size: only in a robustness check (60 applications); result held.
**CASE / C** (one company; self-reported cost). Full text.

**14. Architectural smells and software maintainability.** Jolak, Karlsson, Dobslaw. JSS 2025.
Claim: some smells go with lower maintainability. Evidence: seven smells, 378 versions of eight projects. Most smells correlate negatively with project-level testability, not with project-level modularity; package-level testability is inconsistent. Both outcomes are code metrics, not effort or defects. No effect sizes seen. Inputs: source. Size: not verified (a highlight says size affects both outcomes).
**CASE / C** (outcome partly inside the measure). Abstract only.

**15. Architectural Changes in Code Commits.** Cui, Guo, Liu, Zheng. Internetware 2020.
Claim: architectural change can be detected from a single commit and is frequent. Evidence: 16 Apache projects, 368,847 commits; 53.4% change architecture; no strong correlation with commit size. No quality outcome seen. Inputs: commits. Size: examined, not a control.
**MULTI / C** (authors' own detector). Abstract and search excerpt only.

**16. Symptoms of Architecture Erosion in Code Reviews.** Li, Soliman, Liang, Avgeriou. ICSA 2022.
Claim: reviewers do discuss erosion, and it mostly gets fixed. Evidence: OpenStack Nova and Neutron; 21,274 comments checked, 502 about erosion (2.4%). Cyclic dependency is 11.9% of threads, behind violations (15.9%) and duplicate functionality (15.5%). 89.6% of symptoms addressed. Inputs: review text, manual coding. Size: not applicable.
**CASE / C** (one organisation). Full text, main findings.

**17. Software Architecture Measurement at a Multinational Company.** Wu, Cai, Kazman and others. ECSA 2018.
Claim: a smell-based index per KLOC guides refactoring and tracks productivity. Evidence: Huawei; 24 of 29 projects show a positive correlation with productivity (about a third strong); pilot product A: score +29.71%, person-months per KLOC improved 30%. Mixes code and design smells. Inputs: source, internal effort data. Size: by division only.
**MULTI / C** (one company; authors' tools; weak size handling). Full text.

**18. Towards an Architectural Debt Index.** Roveda, Arcelli Fontana, Pigazzini, Zanoni. SEAA 2018.
Claim: an index from dependency smells, their criticality and history can express architectural debt; built into Arcan, computed on 109 open-source systems. No outcome validation is claimed in the abstract. Inputs: source, history. Size: unknown.
**ARG / C**. Abstract and search excerpts only.

**19. Lack of Consensus Among Technical Debt Tools.** Lefever, Cai, Cervantes, Kazman, Fang. ICSE-SEIP 2021.
Claim: tools disagree, even on size and cycles; code measures pinpoint debt poorly. Evidence: 10 projects, 14,795 files, six tools, 25 measures. After normalising by size, top-file lists barely overlap, and code measures other than size and complexity do not even moderately correlate with change- or error-proneness; co-change measures did better. Inputs: source, history. Size: controlled.
**MULTI / C** (authors own one tool, DV8). Full text, main parts.

**20. Lines of Code and Defects.** Hongyu Zhang. ICSM 2009.
Claim: size ranks modules by defects well. Evidence: Eclipse 2.0, 2.1, 3.0, replicated on NASA data. Largest 20% of Eclipse 3.0 files hold 62.29% of pre-release and 60.62% of post-release defects; Spearman 0.259–0.585. Weibull curves fit (R² about 0.99). Inputs: line counts, tracker. Size: it is the measure.
**CASE / B**. Abstract and the author's slides.

## (a) Breaking cycles: what papers 1–4 show

None shows that breaking cycles reduces defects or effort. Paper 1 is a correlation (0.73–0.89 between cycle size and number of defect-prone members, no size control) and announces the experiment as future work. Paper 2 found almost no cycle breaking to study (0–0.59% of in-cycle components left a cycle) and says it could not answer the question. Paper 3 is the strongest association: 58.3% more defects in-cycle with size controlled, 79.7% (0.318 vs 0.177) in a propensity-matched sample; observational, so no effect of breaking. Paper 4 describes 587 successful and 69 failed untanglings and measures no outcome. The note's sentence stands.

## (b) Graph-only measure, size controlled, among papers 5, 7, 8, 9, 10

Only paper 7 does so cleanly, and only as prediction: dependency network metrics, compared with and added to code metrics that include line counts, helped in 5 of 9 scenarios, sometimes marginally, and lost for defect counts across projects. Paper 8 partly: cluster membership improved a model that already had size (0.130 to 0.183), but its odds ratios are uncontrolled. Papers 5 and 10 do not control size; paper 9 does not either, and its measures are mostly neighbours' code and process metrics. Paper 3, outside this list, is the better evidence: cycle membership and fan-out with SLOC controlled.

## (c) Possible dependencies in Python

A possible dependency is a syntactic dependency that the source does not show explicitly because of dynamic features: the target (or its parent) is not imported and its type is not declared in scope. Type inference recovers candidates; the 2022 study keeps only those with exactly one candidate type. Across 499 projects, 20.47% of the file pairs in "explicit plus uniquely inferred" exist only as possible dependencies (the 2020 abstract says at least 27.93% on 105 projects, a figure whose exact definition I could not check).

So yes, by their definition an import graph misses such pairs. But 20.47% is not a known share of all real dependencies: the explicit side was extracted with the Understand tool (calls and references, not only imports), ambiguous multi-type cases and other dynamic mechanisms are left out, and only correctness of the inferred links was checked, on 8 projects, not completeness.
