# Reading, batch 5: 24 papers

Read in full: 16. Read at the abstract: 7. Title only: 1.
"Read: full" means the text was fetched and the method and result passages were read.

## Papers

### 1. Architecture degradation in open source, a review
Baabad, Zulzalil, Hassan, Baharom. IEEE Access, 2020. https://doi.org/10.1109/ACCESS.2020.3024671
Claim: degradation has known causes, symptoms and remedies. Evidence: 74 primary studies. Symptoms reported: code smells 40%, architecture smells 28%, constraint violations 25%, debt 7%. Metric-based detection is the commonest remedy (20%). Effects are retold study by study, not pooled.
Input: not applicable. Size: the authors warn that class metrics may be biased by size.
Grade: SR, A (maps the field, pools no effect). Read: full.

### 2. Managing architectural technical debt
Besker, Martini, Bosch. Journal of Systems and Software 135, 2018. https://doi.org/10.1016/j.jss.2017.09.025
Claim: debt is described inconsistently; one model can unify it. Evidence: 42 primary studies, 2005 to 2016; no tool covers the whole of it; all the challenges concern maintainability and evolvability.
Input: not applicable. Size: not applicable.
Grade: SR, A. Too little was read to carry a strong claim.
Read: abstract, plus the summary of this paper in Besker's licentiate thesis (Chalmers, 2018).

### 3. Architecture consistency in practice
Ali, Baker, O'Crowley, Herold, Buckley. Empirical Software Engineering 23, 2018. https://doi.org/10.1007/s10664-017-9515-3
Claim: practitioners check consistency informally. Evidence: interviews with 19 engineers from 17 companies, mostly in Ireland. One used a conformance tool. Barriers: the effect of inconsistency is hard to quantify, customers do not see it, people are reluctant to fix it, and mapping code to an architecture seems costly.
Input: human knowledge. Size: not applicable.
Grade: ARG, C (opinion). Read: full.

### 4. Combating architectural degeneration, a survey
Hochstein, Lindvall. Information and Software Technology 47(10), 2005. https://doi.org/10.1016/j.infsof.2004.11.005
Claim (from a search engine's summary of the abstract, not seen directly): a survey of technologies that diagnose and treat degeneration, with its causes and prevention.
Evidence: none obtained. Input: unknown. Size: unknown.
Grade: ARG, C. Read: abstract (second-hand).

### 5. Architectural violations in Clojure services
Silva. Master's dissertation, UFRN, 2025 (in Portuguese). https://repositorio.ufrn.br/handle/123456789/68138
Claim: violations accumulate as code grows. Evidence: 5 services of one company, 5.5 to 25 thousand lines, 13 declared rules, monthly snapshots over 3 to 5 years. Violations against lines of code: Spearman above 0.91 in every service, R² 0.71 to 0.92, 0.4 to 4.2 violations per thousand lines. Four rules were never broken. Two trending series correlate easily; the author also works on these services.
Input: source, git history, written rules. Size: it is the predictor.
Grade: CASE, C (one company). Read: full.

### 6. Comparison of architectural smell detectors for Java
Zhang, Shen, Wan, Wang, Lo, Yang. Journal of Systems and Software 246 (issue dated 2027). https://doi.org/10.1016/j.jss.2026.113193
No abstract or text could be obtained. Nothing is claimed here.
Grade: none. Read: title only.

### 7. Recovering architecture intent from work items
Storck, Eisenreich, Wagner. AISM workshop, 2026. https://doi.org/10.1145/3843775.3844549
Claim: a language model can draw C4 diagrams of the intended architecture from tickets, and they expose drift. Evidence: 2 projects of one company (89 and 193 work items), 3 experts who liked the result, 10 repeated runs. Component counts varied little (coefficient of variation 7% to 16%), edge counts more (up to 38%). Diagrams missed undocumented parts and showed parts never built.
Input: issue tracker, human knowledge. Size: not applicable.
Grade: ARG, C (tool judged by opinion). Read: full.

### 8. Outliers of file-structure evolution
Logemann, Rukmono, Chaudron, Krüger. Empirical Software Engineering 31, 2026. https://doi.org/10.1007/s10664-026-10891-7
Claim: the file tree changes often, and extreme changes often signal mistakes. Evidence: 94,247 GitHub repositories, ten languages, 12.2 million tree changes. 17.9% of commits change the tree; 92.3% of those changes do not alter its depth. 3,049 outliers inspected by hand. No link to defects, effort or dependencies.
Input: git history. Size: not applicable.
Grade: MULTI, B. Read: full.

### 9. Architectural smells and performance
Arcelli Fontana, Camilli, Rendina, Taraboi, Trubiani. EASE, 2023. https://doi.org/10.1145/3593434.3593442
Claim: removing smells improves performance. Evidence: 2 Java benchmark systems (OpenMRS, TeaStore), before and after, 20 runs each. Removing class cycles (30 refactorings): method run time down by up to 47%, memory by up to 20%. Removing God classes: up to 42% and 16%. Large effects in 50% to 90% of hot methods; some methods got worse.
Input: source and running the system. Size: not controlled.
Grade: EXP, C (authors' detector, Arcan; two systems). Read: full (preprint).

### 10. Decay instances on dependency models
Mo, Garcia, Cai, Medvidovic. Managing Technical Debt workshop, 2013. https://doi.org/10.1109/MTD.2013.6608677
Claim: architectural smells that involve concerns can be expressed as patterns over a constraint network and so detected. Evidence: a formalisation and one illustrative system (an emergency response system). No accuracy or outcome is measured.
Input: architecture model and concerns recovered from source, plus thresholds set by an architect. Size: not applicable.
Grade: ARG, C. Read: full.

### 11. Architecture smells and the Pareto principle
Chaniotaki, Sharma. MSR, 2021. https://doi.org/10.1109/MSR52588.2021.00031
Claim: smells often concentrate in few packages. Evidence: 750 Java and 361 C# repositories. In 45.7% of the Java and 65.9% of the C# ones, 20% of packages hold 80% of smells. Lines of code correlates weakly with the concentration category (rho -0.26; larger systems are more concentrated). No outcome is measured.
Input: source. Size: correlated with concentration only.
Grade: MULTI, C (the second author owns the detector). Read: full (preprint).

### 12. How instability smells evolve
Sas, Avgeriou, Arcelli Fontana. ICSME, 2019. https://doi.org/10.1109/ICSME.2019.00090
Claim: smell types persist differently. Evidence: 14 Java projects, 524 versions. A cycle instance has only a 50% chance of lasting beyond 4 to 5 releases; unstable dependencies persist longest; two-element cycles outlast larger shapes. Instances are matched between versions by overlap of members (at least 0.60 or 0.67), so a reshaped cycle counts as gone. No outcome is measured.
Input: compiled code over releases. Size: not controlled.
Grade: MULTI, C (authors' detector, Arcan). Read: full.

### 13. Evolutionary cliques and bug-proneness
Mo, Yin. Information and Software Technology, 2020. https://doi.org/10.1016/j.infsof.2020.106380
Claim: a few groups of files that change together hold most of a project's bug-proneness, and they show design problems. Evidence: 10 open-source projects, 33,099 commits. The abstract gives no effect size; the design problems are shown qualitatively.
Input: git history and issue tracker. Size: not stated in the abstract.
Grade: MULTI, C (the outcome, bug fixing, is partly inside the co-change measure). Read: abstract.

### 14. Predicting architecturally significant issues
Shahbazian, Nam, Medvidovic. MSR, 2018. https://doi.org/10.1145/3196398.3196440
Claim: an issue's text can tell whether fixing it will change the architecture. Evidence: 5 Apache Java systems, 301 versions, 21,062 issues; a label means the recovered architecture changed. Across projects: precision 0.81 to 0.82, recall 0.57 to 0.59. Issue type and priority look much the same for significant issues.
Input: issue tracker and source. Size: not applicable.
Grade: CASE, C (labels come from the group's own recovery and change measures). Read: full.

### 15. Finding violation symptoms in code review
Li, Liang, Avgeriou, Wang. Preprint set for ACM TOSEM, version of 2026. https://arxiv.org/abs/2306.08616
Claim: classifiers can find review comments that name an architecture violation. Evidence: 4 OpenStack and Qt projects, 606 violation comments among 21,583 (2.8%). On a balanced set F1 reaches 0.81 (SVM) and 0.85 (GPT-4o). On a skewed test set (7 violations in 150) the best averages fall to 0.66 (SVM) and 0.53 (GPT-4o). 24 practitioners answered a survey favourably.
Input: review comments. Size: not applicable.
Grade: CASE, B. Read: full.

### 16. Recommending repairs for violations
Terra, Valente, Czarnecki, Bigonha. Software: Practice and Experience, 2013 online. https://doi.org/10.1002/spe.2228
Claim: a tool can suggest the right refactoring for a conformance violation. Evidence: 2 Java systems (21 and 728 thousand lines); architects judged 31 of 41 and 624 of 787 recommendations correct, the latter from a sample of 89. Rules taken from the architect had first to be refined, because many reported violations were not recognised as such.
Input: source and written rules. Size: not applicable.
Grade: CASE, C (authors' tool). Read: full.

### 17. Agglomerations of code anomalies
Oizumi, Garcia, Colanzi, Ferreira, von Staa. SBES, 2014. https://doi.org/10.1109/SBES.2014.18
Claim: architecture problems show as groups of related anomalies more often than as single ones. Evidence: 7 systems, 5,418 anomalies, 2,229 groups. The authors' extended version (JSERD 2015, https://doi.org/10.1186/s40411-015-0025-y, partly read) says groups were at least twice as good in most systems, without statistical tests.
Input: source and human knowledge of the problems. Size: no control reported.
Grade: CASE, C (no size control). Read: abstract.

### 18. Ranking agglomerations of code smells
Vidal, Oizumi, Garcia, Díaz Pace, Marcos. Science of Computer Programming 182, 2019. https://doi.org/10.1016/j.scico.2019.07.003
Claim: ranking groups of smells points developers to places with architecture problems. Evidence: 4 systems, 23 versions, five ranking criteria; the best one correctly prioritised more than 80 problem locations. A second experiment compared its order with developers' order; the abstract as seen gives no result.
Input: source, history, human knowledge. Size: unknown.
Grade: CASE, C (authors' tool). Read: abstract.

### 19. Design rules against other rules
Ernst, Bellomo, Ozkaya, Nord. ICSA, 2017. https://doi.org/10.1109/ICSA.2017.25
Claim: most rules in quality tools are not about design. Evidence: 466 rules of CAST, SonarQube and NDepend: 55% not design, 19% design, 26% disputed among raters. Three outside experts, on the hard cases, agreed poorly (kappa 0.25 to 0.34).
Input: rule descriptions, human judgement. Size: not applicable.
Grade: ARG, C. Read: full.

### 20. Smells and co-change through a pipeline
Bochicchio, Sas, Gilardi, Arcelli Fontana. Information and Software Technology 185, 2025. https://doi.org/10.1016/j.infsof.2025.107783
Claim: files with architectural smells change together more. Evidence: median co-change rate is higher when both files of a pair are smelly than when one is, and higher for one than for none; the result grew more significant as lines of code increased. The abstract gives no project count or effect size.
Input: source and git history. Size: examined, details not seen.
Grade: MULTI (project count not seen), C (authors' detector). Read: abstract.

### 21. Connecting bugs and architecture
Rao, Chimalakonda. ICSA companion, 2024. https://doi.org/10.1109/ICSA-C63560.2024.00025
Claim: tracing where bugs originate would show which ones stem from the architecture or change it. Evidence: none in the abstract; it proposes a framework.
Input: issue tracker and history. Size: not applicable.
Grade: ARG, C. Read: abstract.

### 22. Broken windows in code
Spinellis, Louridas, Kechagia, Sharma. ICSME, 2024. https://doi.org/10.1109/ICSME58944.2024.00044
Claim: a file's existing quality relates to later changes. Evidence: 122 C and Java projects, about two million commits. About 40% of the Java files tested show significant autocorrelation of smell metrics. Developers committed differently to C files by some style metrics, but no significant difference was found for Java smells. The authors claim no causation.
Input: source and git history. Size: not controlled.
Grade: MULTI, C (the outcome is a later value of the same measure). Read: full.

### 23. Coupling in a software portfolio
MacCormack, Lagerström, Mocker, Baldwin. Harvard Business School working paper 17-105, 2017. http://nrs.harvard.edu/urn-3:HUL.InstRepos:33110111
Claim: coupled applications cost more to maintain and are retired less. Evidence: one financial firm, 1,558 applications; 660 in the cost model. Membership of the coupled categories raises adjusted R² from 0.135 to 0.177; indirect measures explain more than direct ones. Mean maintenance cost: in a cycle 498, peripheral 143.
Input: recorded dependencies between applications. Size: application size not controlled.
Grade: CASE, C (no size control; one company). Read: full.

### 24. Modifiability of enterprise architecture
Lagerström, MacCormack, Dreyfus, Baldwin. CSIMQ 19, 2019. https://doi.org/10.7250/csimq.2019-19.05
Claim: applications in the largest cycle cost more to change. Evidence: one biopharmaceutical firm, 77 applications. Core membership adds 0.89 on a 6-step cost scale; adjusted R² rises from 0.18 to 0.26. Direct coupling is weak (p = 0.06). On 60 applications, adding lines of code and files left the result standing.
Input: recorded dependencies; cost estimated by application owners. Size: controlled on a subsample; effect held.
Grade: CASE, C (one company; self-report). Read: full.

## Full text not reached

| No. | Paper | Link |
| --- | --- | --- |
| 2 | Besker and others, architectural technical debt | https://doi.org/10.1016/j.jss.2017.09.025 |
| 4 | Hochstein, Lindvall, degeneration survey | https://doi.org/10.1016/j.infsof.2004.11.005 |
| 6 | Zhang and others, smell detectors | https://doi.org/10.1016/j.jss.2026.113193 |
| 13 | Mo, Yin, evolutionary cliques | https://doi.org/10.1016/j.infsof.2020.106380 |
| 17 | Oizumi and others, SBES version | https://doi.org/10.1109/SBES.2014.18 |
| 18 | Vidal and others, ranking agglomerations | https://doi.org/10.1016/j.scico.2019.07.003 |
| 20 | Bochicchio and others, pipeline (open access, but the sites refused automated fetching; opens in a browser) | https://doi.org/10.1016/j.infsof.2025.107783 |
| 21 | Rao, Chimalakonda, bugs and architecture | https://doi.org/10.1109/ICSA-C63560.2024.00025 |

## What the note must change

1. **Short answer:** "Every link between a structural measure and an outcome is a correlation."
   Too strong. Shown by paper 9 (EXP, C).
   Corrected: "Almost every link between a structural measure and an outcome is a correlation. One small before-and-after experiment on two Java systems removed class cycles and saw run time and memory fall; none that we found shows the same for defects or cost of change."

2. **Table "What ascore covers", Acyclicity:** "The best level is not settled, and no study shows that removing cycles helps."
   Too strong. Paper 9.
   Corrected: "The best level is not settled, and no study shows that removing cycles lowers defects or effort. One exploratory study of two Java systems, with its authors' own detector, saw method run time fall by up to 47% and memory by up to 20% after class cycles were removed."

3. **Section "Cycles":** "Cycles are seldom broken."
   Incomplete: it holds for components leaving a cycle, not for a cycle keeping its members. Paper 12 (MULTI, C).
   Corrected: "Components seldom leave cycles, although one cycle does not stay the same for long: in 14 Java projects a cycle had only a 50% chance of lasting beyond 4 to 5 releases, where a cycle that changed much of its membership counted as gone (Sas, Avgeriou, Arcelli Fontana 2019)."

4. **Section "Propagation cost" (missing finding).** Papers 24 and 23 (both CASE, C). Add: "At the level of whole applications, one firm's applications in the largest dependency cycle cost more to change, also with lines of code controlled on 60 of them (Lagerström and others 2019, cost estimated by their owners), and in another firm indirect coupling explained maintenance cost better than direct coupling, without a control for size (MacCormack and others 2017)."

5. **Section "6. The code matches the intended design" (missing finding).** Paper 5 (CASE, C). Add: "A count of rule violations may mostly follow size: in five Clojure services of one company it rose with lines of code, Spearman above 0.91 over time (Silva 2025), so a boundaries measure should be a share and not a count."

6. **"What could be measured next", item 2:** "The file is intent that the owners declared."
   Incomplete. Paper 16 (CASE, C). Add after it: "A rule file can still misstate the intent: in one study, rules written from the architects' descriptions first reported many violations that an architect did not recognise, and had to be refined (Terra and others 2013)."

7. **"What could be measured next", item 2:** "Review comments that name a violation are a second source of such cases: in one study about 90% of them were followed by a fix."
   Incomplete on how to collect them. Paper 15 (CASE, B). Add: "Finding them automatically still needs a person to check: F1 above 0.8 on a balanced sample fell to 0.66 or less when violations were rare (Li and others 2026)."

8. **Section "What maintainers say" (missing finding).** Paper 3 (ARG, C). Add: "In interviews with 19 engineers, the first barrier to checking code against its architecture was that the effect of a breach is hard to quantify (Ali and others 2018)."
