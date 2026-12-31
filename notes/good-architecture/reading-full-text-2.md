# Reading of batch 2: sources the note had checked at the abstract only

Read on 31 December 2026. 22 sources: 12 read in full (the method and result parts), 10 at the abstract only. "Full" means the passages that carry the method and numbers, not every page. Level letters follow the note's rules.

## The sources

### 1. Smells of two kinds
Arcelli Fontana, Lenarduzzi, Roveda, Taibi. *JSS* 154, 2019. https://arxiv.org/abs/1904.11755
**Claim:** architectural smells are independent of code smells.
**Evidence:** Qualitas Corpus, about 102 Java projects analysed; Kendall correlation of per-class counts. Smells: cyclic, hub-like, unstable dependency, plus "multiple" (a composite); 15 of 19 code smells occurred. Only 14 combinations in nine projects exceeded 0.5.
**Input:** source. **Size:** not controlled; no outcome measured.
**Design MULTI, level C** (authors' tool, Arcan). **Read: full.**

### 2. Smells and change
Sas, Avgeriou, Pigazzini, Arcelli Fontana. *J. Softw. Evol. Proc.* 34(1), 2022. https://doi.org/10.1002/smr.2398 (read as chapter 5 of Sas's thesis, https://darius-sas.github.io/research/thesis/dissertation.pdf)
**Claim:** smelly classes and packages change more often and in larger pieces.
**Evidence:** 31 Java systems. More frequent change in 82% of four-month periods; six systems mostly the opposite. After a smell appeared, frequency rose in 16 systems, fell in 12.
**Input:** source, history. **Size:** compared within size quartiles; effect strong in larger artefacts, weak or reversed in small ones. The before/after test has no size control.
**Design MULTI, level C** (authors' tool). **Read: full.**

### 3. Decay and issues
Le, Link, Shahbazian, Medvidovic. ICSA 2018. https://doi.org/10.1109/icsa.2018.00027
**Claim:** architectural smells go with implementation issues and with commits needing more maintenance effort.
**Evidence:** 421 versions of 8 open-source systems; the abstract gives no effect size.
**Input:** source, issue tracker. **Size:** the abstract does not say.
**Design CASE, level C** (authors' own detectors). **Read: abstract.**

### 4. Design and architecture smells
Sharma, Singh, Spinellis. *EMSE* 25, 2020. https://doi.org/10.1007/s10664-020-09847-2 ; preprint https://www.tusharma.in/preprints/architecture_smells.pdf
**Claim:** the two kinds correlate, mostly do not sit in the same place, and design smells "cause" architecture smells (Granger test).
**Evidence:** 3,073 C# repositories. Spearman 0.85 between smell counts per repository; smell density against lines of code 0.21.
**Input:** source, history. **Size:** the 0.85 is between raw counts, so size can carry it. No outcome.
**Design MULTI, level C** (authors' tool). **Read: full (preprint).**

### 5. Controlling erosion
de Silva, Balasubramaniam. *JSS* 85(1), 2012. https://doi.org/10.1016/j.jss.2011.07.036
**Claim:** techniques fall into those that minimise, prevent and repair erosion; no single one is enough.
**Evidence:** a survey of techniques. Nothing seen shows a systematic search protocol.
**Input:** none. **Size:** not applicable.
**Design ARG, level C** (provisional). **Read: abstract**, and only as a search tool's summary of the St Andrews record.

### 6. Reflexion models
Murphy, Notkin, Sullivan. FSE 1995. https://www.cs.ubc.ca/~murphy/papers/rm/reflexion_model_fse95.pdf
**Claim:** an engineer's high-level model plus a mapping to source yields where they agree (convergence), disagree (divergence) or a link is missing (absence).
**Evidence:** experience reports: NetBSD (250,000 lines, a few hours), Excel (over a million lines, four weeks), a restructuring tool's layers, a 6,000-line subsystem, a student compiler. No outcome measured.
**Input:** source, human intent. **Size:** not applicable.
**Design ARG, level C.** **Read: full.**

### 7. Structural and logical dependencies
Oliva, Gerosa. SBES 2011. https://doi.org/10.1109/SBES.2011.39
**Claim:** the two kinds are largely different.
**Evidence:** 150,000 commits from the Apache repository. 91% of logical (co-change) dependencies join artefacts with no structural relation; "some evidence" that structural dependencies do not lead to logical ones in most situations.
**Input:** source, history. **Size:** the abstract does not say; no outcome.
**Design MULTI, level B.** **Read: abstract.**

### 8. Co-change and defects
Amaral, Oliveira, Luz, Fortes, Bonifácio, Alencar, Monteiro, Pinto, Lo. "How (Not) to Find Bugs: The Interplay Between Merge Conflicts, Co-Changes, and Bugs". ICSME 2020. https://doi.org/10.1109/ICSME46990.2020.00049
**Claim:** co-change metrics have a negligible to small correlation with defect density.
**Evidence:** 29 Apache Java projects. "Defect density" is bug-fix commits divided by all commits of a component, not defects per line. Correlation with the count of bug fixes is small (under 0.5) or negligible in over 80% of projects. Components with more than 25 coupled classes (or a coupling sum over 75) were removed.
**Input:** history, tracker. **Size:** not controlled.
**Design MULTI, level C** (no size control). **Read: full.**

### 9. Mining version histories
Zimmermann, Weißgerber, Diehl, Zeller. *IEEE TSE* 31(6), 2005. https://doi.org/10.1109/TSE.2005.72
**Claim:** history predicts which other places a change should touch, including coupling program analysis cannot see.
**Evidence:** eight open-source projects, over 100,000 transactions. At file level, suggestions in 82% of queries, recall 25%, a correct one among the top three in 72% of those. Missing-change warnings are rare (3%) with 2% false alarms.
**Input:** history. **Size:** not relevant to the claim.
**Design CASE, level B.** **Read: full.**

### 10. Ownership
Bird, Nagappan, Murphy, Gall, Devanbu. ESEC/FSE 2011. https://doi.org/10.1145/2025113.2025119
**Claim:** many low-expertise contributors go with more failures.
**Evidence:** Windows Vista and Windows 7 binaries. Adding the count of minor contributors to size, churn and complexity raised explained variance in pre-release failures from 26% to 46% (Vista) and 24% to 70% (Windows 7).
**Input:** history. **Size:** controlled; ownership effect remained.
**Design CASE, level C** (one company). **Read: full.**

### 11. Is cohesion and coupling enough
Candela, Bavota, Russo, Oliveto. *TOSEM* 25(3), 2016. https://doi.org/10.1145/2928268
**Claim:** the abstract states the question (do developers seek a balance of cohesion and coupling?) and no answer.
**Evidence:** package cohesion and coupling of 100 open-source systems; survey of 29 developers. No result in the abstract.
**Input:** source, human knowledge. **Size:** unknown.
**Design MULTI, level B.** **Read: abstract.**

### 12. Architecture recovery
Garcia, Ivkovic, Medvidovic. ASE 2013. https://doi.org/10.1109/ASE.2013.6693106
**Claim:** two of six recovery techniques usually beat the rest, but even the best is surprisingly inaccurate.
**Evidence:** eight independently verified ground-truth architectures of open-source systems; the abstract gives no accuracy figures.
**Input:** source, human knowledge. **Size:** not applicable.
**Design CASE, level B.** **Read: abstract.**

### 13. Quality and refactoring
Bavota, De Lucia, Di Penta, Oliveto, Palomba. *JSS* 107, 2015. https://doi.org/10.1016/j.jss.2015.05.024 ; preprint https://fpalomba.github.io/pdf/Journals/J2.pdf
**Claim:** more often than not, quality metrics show no clear relation to where refactoring happens.
**Evidence:** Ant, ArgoUML, Xerces; 63 releases; 12,922 checked refactorings. 42% on smelly code; 7% of all removed the smell.
**Input:** source, history. **Size:** lines of code was in the models and was one of the better signals (odds ratio above 1 in 71% of its significant cases).
**Design CASE, level B.** **Read: full.**

### 14. Developers' view of coupling
Bavota, Dit, Oliveto, Di Penta, Poshyvanyk, De Lucia. ICSE 2013. https://people.lu.usi.ch/bavotg/papers/icse2013_Coupling.pdf
**Claim:** semantic coupling (shared words in code and comments) matches developers' judgement better than structural, dynamic or logical coupling.
**Evidence:** ArgoUML, JHotDraw, jEdit; 16 class pairs each; 64 outside raters and 12 project developers. Structural did reasonably well too.
**Input:** source, execution, history, human ratings. **Size:** not controlled.
**Design CASE, level C** (self-report). **Read: full.**

### 15. Detecting architectural change
Mondal, Schneider, Roy, Roy. *JSS*, 2022. https://doi.org/10.1016/j.jss.2022.111505
**Claim:** most detection techniques are heavyweight, and automatic classification of changes is not yet good enough for practice.
**Evidence:** a literature survey; its counts were not seen.
**Input:** none. **Size:** not applicable.
**Design SR, level A** by the rules, but nothing should rest on it unread. **Read: abstract**, only as a search tool's summary.

### 16. Predicting architectural change per commit
Zhan, Mo, Jiang, Wang. *IEEE TSE*, 2025. https://doi.org/10.1109/TSE.2025.3587849
**Claim:** the architecture is stable after most commits, and how much a commit will change it can be predicted.
**Evidence:** 30 projects; 27% of commits changed the architecture.
**Input:** source, history. **Size:** the abstract does not say.
**Design MULTI, level B.** **Read: abstract.**

### 17. Architectural evolution
Behnamghader, Le, Garcia, Link, Shahbazian, Medvidovic. *EMSE* 22, 2017. https://doi.org/10.1007/s10664-016-9466-0 ; preprint https://behnamghader.net/publications/behnamghader16emse.pdf
**Claim:** large architectural change happens between minor versions too; the package structure is a limited, sometimes misleading view of the architecture.
**Evidence:** several hundred versions of 23 open-source systems, three recovery views.
**Input:** source. **Size:** not applicable; no outcome.
**Design MULTI, level C** (authors' tool, ARCADE). **Read: full (preprint).**

### 18. Dependencies Python hides
Jin, Cai, Kazman, Zhang, Zheng, Liu. ASE 2020. https://par.nsf.gov/servlets/purl/10300792 (journal version, *IEEE TSE* 2022: https://par.nsf.gov/servlets/purl/10380027)
**Claim:** ignoring type-inferred "possible" dependencies distorts architecture measures.
**Evidence:** 105 Python projects: mean propagation cost 15.52% without them, 27.23% with. On 40 projects, decoupling level tracked history better with them (e.g. −0.620 to −0.709). Their files cost 32% more to maintain.
**Input:** source, history. **Size:** not controlled (ASE).
**Design MULTI, level C** (authors' tools). **Read: full.**

### 19. Smells and maintainability
Jolak, Karlsson, Dobslaw. *JSS*, 2025 (open access, CC BY). https://doi.org/10.1016/j.jss.2025.112382
**Claim:** most smells correlate negatively with project-level testability, not with project-level modularity; package-level results are mixed.
**Evidence:** seven smells, 378 versions of eight projects. Both sides are computed from code; no defects or effort.
**Input:** source. **Size:** the abstract does not say.
**Design CASE, level C** (authors' tool). **Read: abstract.**

### 20. Architectural changes in commits
Cui, Guo, Liu, Zheng. Internetware 2020. https://doi.org/10.1145/3457913.3457924
**Claim:** architectural changes can be spotted from a commit alone, without recovering the architecture.
**Evidence:** 368,847 commits of 16 Apache projects; the abstract gives no result figures.
**Input:** history. **Size:** commit size is studied; result not in the abstract.
**Design MULTI, level B.** **Read: abstract.**

### 21. Architectural debt index
Roveda, Arcelli Fontana, Pigazzini, Zanoni. SEAA 2018. https://doi.org/10.1109/SEAA.2018.00073
**Claim:** an index built from dependency smells, their criticality and history can express architectural debt.
**Evidence:** the abstract describes the index and its tool (Arcan); no validation is stated.
**Input:** source, history. **Size:** not stated.
**Design ARG, level C.** **Read: abstract.**

### 22. Loosely coupled architecture
Forsgren, Brown, Humble, Kersten, Kim, *2017 State of DevOps Report*, Puppet and DORA. https://dora.dev/publications/pdf/state-of-devops-2017.pdf
**Claim:** "Loosely coupled architectures and teams are the strongest predictor of continuous delivery." It also calls a list of team abilities (change design without outside permission, deploy on demand, test without an integrated environment, and others) the "biggest contributor".
**Evidence:** survey; over 27,000 responses across six years.
**Input:** human answers. **Size:** no code measured.
**Design MULTI, level C** (self-report). **Read: full (architecture and delivery sections).**

## Full text not reached

- Le and others 2018, ICSA: https://doi.org/10.1109/ICSA.2018.00027
- de Silva, Balasubramaniam 2012, JSS: https://doi.org/10.1016/j.jss.2011.07.036 (not even the publisher's abstract was retrieved)
- Oliva, Gerosa 2011, SBES: https://doi.org/10.1109/SBES.2011.39
- Candela and others 2016, TOSEM: https://doi.org/10.1145/2928268
- Garcia, Ivkovic, Medvidovic 2013, ASE: https://doi.org/10.1109/ASE.2013.6693106
- Mondal and others 2022, JSS: https://doi.org/10.1016/j.jss.2022.111505 (preprint record https://doi.org/10.2139/ssrn.4021915)
- Zhan and others 2025, TSE: https://doi.org/10.1109/TSE.2025.3587849
- Jolak and others 2025, JSS: https://doi.org/10.1016/j.jss.2025.112382 (open access; the publisher refused the automated fetch and the university repository was down for maintenance, so a browser should get it)
- Cui and others 2020, Internetware: https://doi.org/10.1145/3457913.3457924
- Roveda and others 2018, SEAA: https://doi.org/10.1109/SEAA.2018.00073 (repository copy behind a browser check: https://boa.unimib.it/handle/10281/215588)

## What the note must change

1. **Wrong.** "found little or no correlation between co-change and the density of defects, which is defects per line. Our reading, not theirs: here too size and the volume of change may carry much of the effect." (Amaral, source 8.) Corrected: "found a negligible to small correlation between co-change and the share of a component's commits that were bug fixes, which they call defect density. Size was not controlled, and the most co-changed components were removed before the analysis. Dividing by the number of commits takes out the volume of change, which may be why the link is weaker than in earlier studies (our reading)." Register: `MULTI | C; no size control | F`.

2. **Unsupported at the level read.** "asked 29 developers and measured 100 systems: cohesion and coupling alone do not explain how developers divide code into modules." and, in the coverage table, "and developers do not divide code by cohesion and coupling alone." (Candela, source 11: the abstract states no result.) Corrected: "asked whether developers divide code by cohesion and coupling (29 developers, 100 systems); we have not read the answer." Drop the clause from the Modularity row until the paper is read.

3. **Wrong for one study.** "None of these compares clearly against size alone." (Sas, source 2.) Corrected: "Sas and others compare within groups of similar size: the link holds for larger classes and packages and is weak or reversed in small ones. The others do not compare clearly against size."

4. **Incomplete and too clean.** "found on 31 Java systems that files with smells change more often." (Source 2.) Corrected: "found on 31 Java systems that classes and packages with smells changed more often in 82% of four-month periods. After a smell appeared, change became more frequent in 16 systems and less frequent in 12." Register: `MULTI | C; authors' tool | F`.

5. **Wrong in the count and scope.** "showed that four such smells rarely coincide with 19 code smells, so they carry other information." The sentence before lists the god component, which this study did not test. (Source 1.) Corrected: "showed on about 100 Java projects that cyclic, hub-like and unstable dependencies (and the combination of them) seldom correlate with the code smells found (15 of 19 occurred). The god component was not tested, and no outcome was measured."

6. **Too strong.** "found that most structural dependencies produce no co-change at all." (Oliva, source 7.) Corrected: "found some evidence that structural dependencies do not lead to co-change in most cases, and that 91% of co-change links join artefacts with no structural relation." Add to the register, where it is missing: `Oliva, Gerosa 2011 | Structural against logical dependencies | MULTI | B | A`.

7. **Too strong.** "found on three Java projects that metrics do not show where refactoring happens." (Source 13.) Corrected: "found on three Java projects that more often than not quality metrics show no clear relation to where refactoring happens; lines of code was one of the better signals." Register: `CASE | B | F`.

8. **Incomplete.** "The DORA reports name a loosely coupled architecture as the strongest predictor of continuous delivery" (and the Short answer's sources for meaning 4). (Source 22.) Corrected: "The 2017 DORA report names 'loosely coupled architectures and teams', taken together, as the strongest predictor of continuous delivery." Register: 2017 report read in full.

9. **Grade not supported.** Register: "de Silva, Balasubramaniam 2012 | Controlling erosion, a survey | SR | B; abstract only". (Source 5.) Nothing seen shows a systematic search. Corrected: `ARG | C | A`, to be revisited once read.

10. **Register inconsistent with the note's own rules.** Rows for Sas (open source), Zhan, Cui and Jolak are lowered for "abstract only", which is not among the reasons the note gives for lowering a level. Either add that reason to "Grading" or relabel with the real ones: authors' tool (Sas, Jolak; level C), none (Zhan, Cui; level B). Split the joint row "Jolak; Roveda; Cui".

11. **Missing source.** Add to the register: `Le and others 2018 | Smells, issues and effort, 8 systems | CASE | C; authors' tool | A`. The register's total of rows and the counts per level need recounting after items 6, 7, 9, 10 and 11.

12. **Add, "A change does not spread" (propagation cost) or "What an import graph cannot show":** "In 105 Python projects, adding dependencies found by type inference raised mean propagation cost from 15.52% to 27.23% and made decoupling level track change history better (Jin and others 2020, authors' tools)." (Source 18.)

13. **Add, coverage table or "Parts can be worked on apart", on folders as modules:** "A study of 23 systems found the package structure a limited and sometimes misleading view of the architecture, which bears on scoring modularity over folders (Behnamghader and others 2017, authors' own comparison, no outcome)." (Source 17.)

14. **Add, "Tests against human judgement":** "On three Java systems, developers' ratings of how coupled two classes are agreed better with shared vocabulary than with calls between them (Bavota and others 2013)." (Source 14.)

15. **Add, "What an import graph cannot show" (who works on what):** "In Windows Vista and 7 the number of minor contributors added much to explained failures beyond size, churn and complexity (Bird and others 2011, one company)." (Source 10.)
