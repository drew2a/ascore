# Papers found by walking the citation graph

Written 31 December 2026 for the note on what "good architecture" means.

**Design:** SR = systematic review or mapping study; EXP = experiment or before-and-after study of a deliberate change; MULTI = observational, ten or more systems; CASE = fewer than ten systems or one company; ARG = argument, tool description, position paper, opinion survey.

**Level:** natural level SR = A; EXP, MULTI, CASE = B; ARG = C. One step down for each listed weakness, never below C. The "no size control" step is applied only where a paper links a measure to an outcome.

**Read:** "full" means the text was fetched and the passages that carry the claim and the numbers were checked, not that every page was read. "Abstract" means abstract or publisher record only.

## The papers

**1. Schröter, Zimmermann, Zeller. ISESE 2006. Predicting component failures at design time.**
Claim: what a component imports predicts its post-release failures. Evidence: one system, 52 Eclipse plug-ins. Package level, classes imported: precision 0.67, recall 0.69 (random 0.37) on 2.0; 0.59, 0.72 (random 0.42) on 2.1; top 5% precision 0.90. File level much weaker. No size control. Input: source, bug tracker and history for training.
CASE. **C** (one system; no size control). Full.

**2. Nagappan, Ball, Zeller. ICSE 2006. Mining metrics to predict component failures.**
Claim: complexity metrics correlate with post-release defects, but no set works in every project. Evidence: five Microsoft components, 37 to 511 KLOC. Predictors transfer only between similar projects. Fan-in and fan-out here count function calls, not imports. No size control. Input: source, bug database.
CASE. **C** (one company; no size control). Full.

**3. Kouroshfar, Mirakhorli, Bagheri, Xiao, Malek, Cai. MSR 2015. Role of software architecture in evolution and quality.**
Claim: co-changes that cross module boundaries go with more defects than co-changes inside a module. Evidence: five Apache projects, Hadoop with a hand-recovered architecture, one commercial system. Negative binomial regression with lines of code controlled; the cross-module term stays significant, the inside-module term often does not. Number of changes is not controlled. Input: source (recovered modules), history, bug references.
CASE. **B**. Full.

**4. Schwanke, Xiao, Cai. ICSE 2013 (practice track). Architecture quality by structure plus history.**
Claim: structure and history together find architecture problems. Evidence: one industrial Java system. Rank correlation with bugs: file size 0.58, change count 0.66, fan-out 0.45, fan-in 0.09. No partial correlation. The team accepted and made a refactoring; no outcome measured. Input: source, history, issue tracker.
CASE. **C** (one system; no size control). Full.

**5. Mo, Snipes, Cai, Ramaswamy, Kazman, Naedele. ASE 2018. Experiences applying automated architecture analysis tool suites.**
Claim: decoupling level, propagation cost and flaw lists help teams decide whether and where to refactor. Evidence: eight projects at ABB; interviews; scores matched practitioners' intuitions; six teams decided on or began refactoring. Feedback on "root" detection was divided. No measured outcome. Input: source, history, issues.
CASE. **C** (one company; authors' tool; self-report). Full.

**6. Xiao, Cai, Kazman. ICSE 2014. Design rule spaces.**
Claim: error-prone files cluster in a few overlapping subsystems led by interfaces. Evidence: JBoss, Hadoop Common, Eclipse JDT; five such spaces capture 52% to 89% of the error-prone files. No size control. Input: source, history, bug references.
CASE. **C** (no size control; authors' tool; history enters both sides). Full.

**7. Xiao, Cai, Kazman, Mo, Feng. ICSE 2016. Identifying and quantifying architectural debt.**
Claim: a few connected file groups consume much maintenance effort. Evidence: seven Apache projects; debts take 51% to 85% of effort; the top five cover 8% to 25% of error-prone files and 20% to 61% of effort. Size is only inspected: debts contain files of all sizes. Input: source, history, issues.
CASE. **C** (no size control; authors' tool; debts are built from the churn they explain). Full.

**8. Same group. IEEE TSE 2022 (online 2021). Compound architectural debts.**
Claim: debts can be located and their next-release cost predicted. Evidence: 18 projects; debts draw about twice the effort their file count would suggest; most grow linearly; cost predicted within 10% for 82% to 100% of debts. Lines of code do not explain which files are chosen. No regression on size. Input: source, history, issues.
MULTI. **C** (authors' tool; outcome inside the measure; no size control in a model). Full.

**9a. Le, Behnamghader, Garcia, Link, Shahbazian, Medvidovic. MSR 2015. Architectural change in open source.**
Claim: architecture changes heavily even between minor versions; version numbers are a poor guide. Evidence: 14 Apache systems, 572 versions, 118.3 MSLOC, three recovery techniques. Measures how much recovered architectures differ, not whether they got better. No outcome, no developer intent. Input: source of releases.
MULTI. **C** (authors' tool). Full.

**9b. Behnamghader et al. Empirical Software Engineering 2017 (online 2016). Large-scale study of architectural evolution.**
Extension of 9a to 23 systems and several hundred versions. The abstract and an editorial say the findings corroborate widely held views about when and how architectures change. Detailed findings were not reachable. Input: source of releases.
MULTI. **C** (authors' tool). Abstract.

**10. Le, Carrillo, Capilla, Medvidovic. WICSA 2016. Relating architectural decay and sustainability.**
A position paper: a taxonomy of architectural smells, metrics and the quality attributes they are said to affect, with initial results. No finding to rest a claim on. Input: source.
ARG. **C**. Abstract.

**11. Nord, Ozkaya, Kruchten, Gonzalez-Rojas. WICSA/ECSA 2012. In search of a metric for architectural technical debt.**
Claim: a rework metric computed from dependencies can compare a quick path with a designed one. Evidence: one system in development (DRNEP); in the modelled quick path, rework reaches 55% of cost. These are modelled, not observed, costs. Input: planned architecture and human estimates.
ARG. **C**. Full.

**12. Zhan, Mo, Jiang, Wang. IEEE TSE 2025. Just-in-time prediction of architectural changes.**
Claim: commit metrics can forecast how much architecture a commit will change. Evidence: thirty projects; 27% of commits induced architectural changes. Predicts the amount of change, not improvement, and the abstract names no intent labels. Input: history and source.
MULTI. **B**, provisional: size control cannot be judged from the abstract. Abstract.

**13. Mondal, Schneider, Roy, Roy. JSS 2022. Survey of architectural change detection and categorisation.**
A survey of how changes are detected and labelled. Its reported conclusion: automatic classification of architectural changes is not yet reliable enough for real use. No effect sizes. Input: not applicable.
SR. **A**, but only search-result fragments of the abstract were read; publisher mirrors refused the fetch.

**14. Soliman, Albonico, Malavolta, Wortmann. IST 2025. Mining repositories for software architecture.**
Mapping study: 151 primary studies out of 2,442 candidates. Most support architectural analysis, few support evaluation; source repositories and issue trackers are the usual data. It maps goals and methods and pools no effect. Input: not applicable.
SR. **A** for what is studied, silent on whether measures work. Full.

**15. Baabad, Zulzalil, Hassan, Baharom. IEEE Access 2022. Architectural erosion metrics.**
Mapping study: 43 papers, nearly 100 metrics, nine categories. Dependency coupling is the largest group (24%). Every included study has some empirical validation (79% empirical only, 21% also theoretical), which counts whether validation was attempted, not how strong it was. Input: not applicable.
SR. **A** for the inventory, weak for validity. Full.

**16. Li, Liang, Avgeriou. IST 2023. Violation symptoms indicating architecture erosion.**
Claim: reviewers name violations in recognisable ways and most get fixed. Evidence: 606 of 21,583 review comments from four OpenStack and Qt projects, hand-coded; about 90% were refactored or removed, 9.6% ignored. Seeing a violation needs the intended design. Input: human review text.
CASE. **B** (descriptive). Full.

**17. Zhong, Feitosa, Avgeriou, Huang, Li, Zhang. ICSE 2025. PairSmell.**
Claim: file pairs placed against the consensus of four clustering tools are design flaws. Evidence: 20 C/C++ and Java projects; wrongly separated pairs co-change 190% more, wrongly joined pairs 35% less; the second is significant only over 100 commits. No size control. Input: source; history to evaluate.
MULTI. **C** (authors' own measure; no size control). Full.

**18. Wan, Zhang, Xia, Jiang, Lo. ESEC/FSE 2023. Software architecture in practice.**
Interviews with 32 practitioners from 21 organisations. Challenges centre on management, documentation, tooling and process. Practitioners say measures matter but existing ones can be shallow and miss deep problems. Input: not applicable.
ARG (opinion). **C**. Full.

**19. Rodrigues, Marques Neto. SBQS 2026. Architectural smells in LLM-generated code.**
Claim: multi-turn generation accumulates more smells than one-shot. Evidence: generated JavaScript/TypeScript systems from five tools; 13 smell instances one-shot against 42 multi-turn; models removed cycles and hubs, not god components fully. The abstract mentions no size control. Input: source.
EXP. **C** (authors' tool; no size control). Abstract.

**20. Sharma, Singh, Spinellis. EMSE 2020. Design and architecture smells.**
Claim: smell kinds are correlated, rarely in the same place, and design smells cause architecture smells (a causality test on history). Evidence: 3,073 C# repositories, over 118 MLOC. Smell density did not depend on repository size. No external outcome. Input: source, history.
MULTI. **C** (authors' detector). Abstract.

**21. Martini, Arcelli Fontana, Biaggi, Roveda. ECSA 2018. Prioritising architectural debt through smells.**
Claim: practitioners value automatic detection and prefer to fix the debt with the worst effect, even when fixing costs more. Evidence: four projects in one company; questionnaires, interviews, code inspection. Input: source and human judgement.
CASE. **C** (one company; self-report). Abstract, seen only through search summaries.

**22. Wong, Cai, Valetto, Simeonov, Sethi. ASE 2009. Design rule hierarchies and parallel tasks.**
Claim: modules in the same layer of the hierarchy can be worked on apart. Evidence: Apache Ant, 19 months; developers on same-layer modules communicated significantly less than others on the mailing list. A second check on the authors' own tool. Input: source; history and mail to evaluate.
CASE. **C** (one system; no size control; authors' method). Full.

## Found while searching for question (a), not in the list

**Paixao, Krinke, Han, Ragkhitwetsagul, Harman. IEEE TSE (online 2019, vol. 47, 2021). The impact of code review on architectural changes.** https://discovery.ucl.ac.uk/10085741/1/08697147.pdf
Seven open-source Java systems, 18,400 reviews, 51,889 revisions. Package cohesion and coupling from the file dependency graph, before and after. The authors kept the 731 reviews (17.5% of those with architectural change) whose values moved unusually far, and labelled intent by hand. Of the reviews meant as refactoring, 81 (40%) made cohesion or coupling worse. Summing the refactoring rows of their Table 6 (our arithmetic): coupling improved in 56 of 135 cases (41%), cohesion in 64 of 108 (59%). Developers discussed structure in only 31% of the significant reviews.
CASE. **B** (seven systems; no size control applies to an intent-versus-direction count). Full (TSE accepted version). An earlier four-system version appeared at ASE 2017.

Others, weaker for this purpose:

- Stroggylos and Spinellis, WoSQ 2007 (full): commits marked as refactoring in httpd, Log4J, MySQL Connector/J and Hibernate; several class metrics got worse. Class and module level, not the whole graph.
- AlOmar et al. 2019, arXiv:1907.04797 (abstract): 1,245 commits with a stated quality aim from 3,795 Java projects. Class metrics.
- Cui et al., Internetware 2020, 10.1145/3457913.3457924 (abstract): 368,847 commits of 16 Apache projects; how often and with what intent architecture changes. The abstract reports no before-and-after quality direction.
- Paixao et al., IEEE TEVC 2018 (search summary only; PDF fetch failed): 233 releases of 10 systems; developers' module structure scores much better on cohesion and coupling than chance, with room to improve. Releases, not labelled commits.

## (a) Is the note's "no independent study" claim refuted?

Partly, and the sentence should change. None of papers 9, 12 or 13 refutes it: 9 measures how much architecture changes between releases, 12 predicts how much a commit will change it, and 13 surveys detection and labelling. Paixao et al. (TSE) does come close. It is independent, takes many changes that developers meant as refactoring, computes whole-system cohesion and coupling from the dependency graph before and after, and reports how often they got worse (40%). It differs in that the label is "refactoring" assigned by the researchers, not "architectural" by developers; the sample is only the changes that moved the metrics most; there are seven Java systems; and it has no cycles or propagation cost. A safe wording: "The nearest study we found (Paixao and others) covers seven Java systems and two measures, on changes chosen because those measures moved a lot; 40% of intended refactorings made one worse. We found none that takes a sample of clean-ups not chosen by the measure, in several languages, and tests several graph measures." The search was broad but not systematic, so "we found none" is the most that can be said.

## (b) Is any import-only or dependency-only measure tested against an outcome with size controlled?

Not among these 22. Paper 1 is the closest and does not do it. Its input is which names each file or package imports, used as yes/no or count features in a model trained on past failures of other plug-ins. It is not a property of the graph's shape, and size is never controlled, so a component that imports more (and is probably bigger) may be flagged partly for its size. The strong result is at package level (precision 0.67 against a base rate of 0.37, recall 0.69); the abstract's headline is 90% precision in the top 5% "against 33% by chance", but its own tables give base rates of 37% and 42% for packages. It shows that imports carry information about the problem domain, not that a structure is good or bad. Paper 4 reports raw correlations where file size beats fan-out and fan-in. Paper 3 controls size but its measure needs co-change history. Papers 6 to 8 need history too. The note's existing evidence from MacCormack and Sturtevant remains the case for coupling after size control; nothing here adds to it.

## Which papers add the most

1. Paixao et al. (TSE), found in the search: changes the gap statement.
2. Paper 1: the only import-based prediction, and a clear limit on what it shows.
3. Paper 3: the one outcome study in the list that controls for size.
4. Paper 4: a small but direct comparison in which size beats fan-out and fan-in.
