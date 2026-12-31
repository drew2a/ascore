# Architecture-level measures, 2000-2026: definitions, evidence, inputs

Status tags: **[read]** full text fetched and the claim checked; **[summary]** checked only against an abstract, author page or search summary; **[memory]** from memory, not verified.
Inputs: S = static source, H = git history, I = issue tracker, R = run-time, K = human knowledge.

## Bottom line

- "Good architecture" means one of five things: (a) changes do not propagate (coupling, propagation cost, cycles, core size); (b) modules can be replaced and worked on independently (design rules, decoupling level, "loosely coupled"); (c) no known bad structures (smells, anti-patterns); (d) code matches the intended design (erosion, conformance); (e) the structure matches the organisation (mirroring, congruence).
- Source-only structure is linked to outcomes, mostly at file level, observationally, with size as a strong confounder. History and organisation measures tend to do better where compared.
- Very little tests whether an architecture metric agrees with humans or moves correctly under a known refactoring, and what exists is mixed (section 9).

## 1. Design structure matrices and design rules

**Baldwin & Clark, *Design Rules*, MIT Press, 2000.** [memory] Modularity creates option value: independent modules behind stable design rules can be replaced separately. Theory, not an outcome test. Input: S or K.

**MacCormack, Rusnak, Baldwin 2006, Management Science 52(7).** [read, working paper] https://www.hbs.edu/ris/Publication%20Files/05-016.pdf ; doi 10.1287/mnsc.1060.0552. Propagation cost (PC) is the share of the system reachable, directly or indirectly, from an average file. First Mozilla 17.35% against Linux 5.16% (5.82% in a size-matched comparison); Mozilla's deliberate redesign cut it to 2.78%. Input: S. No defect or effort outcome; two systems.

**MacCormack, Baldwin, Rusnak 2012, Research Policy 41(8).** [read, working paper] https://www.hbs.edu/ris/Publication%20Files/08-039_1861e507-1dc1-4602-85b8-90d71559d85b.pdf . Matched product pairs: the loosely coupled (open-source) organisation produced the more modular product in every pair, PC differing up to about eightfold (e.g. 7.7% vs 47.1%). Input: S. Outcome is structure, not quality; few pairs, organisation type confounded with much else.

**Baldwin, MacCormack, Rusnak 2014, Research Policy 43(8), "Hidden structure".** [read] https://dash.harvard.edu/handle/1/10646422 . 1,286 releases: most systems have a core-periphery shape, the core being the largest cyclic group (mean 16% of files, range 1-75%). Classification uses thresholds (core above about 5-6%). Input: S. Descriptive; no outcome.

**MacCormack & Sturtevant 2016, J. Systems and Software 120.** [read] doi 10.1016/j.jss.2016.06.007. Two proprietary systems with 20,000+ files each. In the hierarchical one (core 2.9%, PC 2.2%) highly coupled "central" files are 31% of files and 70% of defect-related activity; in the core-periphery one (core 25.8%, PC 22.2%) core files are 26% and 62%. Estimated maintenance cost per line: central over 15 times peripheral in the first, about 3 times in the second. Coupling stays significant after LOC, max cyclomatic complexity and language; pseudo-R2 rises from 0.057 to 0.148 and from 0.088 to 0.122. Objections: two systems; defect activity is patch count; the cost split assumes every patch costs the same and ignores complexity. Input: S + I/H (outcome).

**Sturtevant 2013, MIT PhD thesis.** [read] https://dsmsuite.github.io/external/CostOfComplexityReport.pdf . One firm, eight versions: architectural complexity could account for 50% drops in productivity, threefold defect density and order-of-magnitude differences in staff turnover. Against periphery files, utility files have 48% more defects, control files 2.4x, core files 3.4x; high-McCabe files have 2.1x the bug fixes of low ones. One company, not peer-reviewed as a whole. Input: S + H, I, HR records.

## 2. Design rule spaces, hotspots, decoupling level (Kazman, Cai, Xiao, Mo)

**Mo, Cai, Kazman, Xiao, WICSA 2015** (hotspot patterns) and **Mo, Cai, Kazman, Xiao, Feng, "Architecture anti-patterns", TSE 47(5), 2021.** [read, TSE] https://www.cs.drexel.edu/~yc349/papers/2019/tse2019.pdf . Six patterns: Unstable Interface, Modularity Violation Group, Unhealthy Inheritance, Crossing, Clique, Package Cycle. 19 projects (15 open, 4 commercial): files in them are more bug- and change-prone, more so with each additional pattern; Unstable Interface and Crossing contribute most. Input: **S + H** (Unstable Interface, Crossing and Modularity Violation need co-change). Objections: the history-based patterns partly contain the outcome (change frequency); the authors admit file size is only partly addressed.

**Mo et al., ICSE 2016, "Decoupling Level".** [read] https://www.cs.drexel.edu/~yc349/papers/2016/icse2016-DL.pdf . DL scores how much of the system splits into small independent modules in a design-rule hierarchy. Measured on 108 open and 21 industrial projects; stable across non-refactoring releases. Against history-based measures of how separately files and committers change, on the 41 projects with usable history DL correlates between -0.61 and -0.77, PC up to +0.68, Independence Level about -0.5. Input: **S only** (history used for validation). Objections: PC is size-sensitive (DL's motivation); no agreement with human judgement; Google found no relation (section 9).

**Kazman et al., ICSE 2015, "Locating the architectural roots of technical debt".** [summary, SEI blog] https://www.sei.cmu.edu/blog/a-case-study-in-locating-the-architectural-roots-of-technical-debt/ . One industrial project of 797 files: three roots covering 291 files; refactoring estimated at 14 person-months against 41 saved per year. The benefit is a projection, not a measurement. Input: S + H + I. Tooling is DV8/Titan; the authors have an interest in it.

## 3. Architectural smells

**Garcia, Popescu, Edwards, Medvidovic, CSMR 2009.** [memory] Catalogue: connector envy, scattered functionality, ambiguous interface, extraneous connector. Proposal without outcome evidence. Input: S + K (concerns, components).

**Le, Link, Shahbazian, Medvidovic, ICSA 2018** (and Le et al. 2016). [summary] doi 10.1109/ICSA.2018.00027. Smells over hundreds of versions of open systems correlate with implementation issues and change. I did not obtain effect sizes. **Le, Karthik, Laser, Medvidovic, ICSA 2021** [read] https://arxiv.org/abs/2102.09835 : 10 systems, 466 versions, 11 smells on recovered architectures predict issue- and change-proneness with precision and recall 70-95% for some views; cross-project models lose under 10%. Input: S (recovery) + I. Objections: depends on the recovery technique; no clear comparison against size alone.

**Fontana, Lenarduzzi, Roveda, Taibi, JSS 154, 2019.** [read, abstract] https://arxiv.org/abs/1904.11755 . Four Arcan-type architectural smells rarely correlate with 19 code smells, so they carry different information. It does not show they are harmful. Input: S.

**Sas, Avgeriou, Uyumaz, EMSE 27, 2022.** [read, partly] https://arxiv.org/abs/2203.08702 . 9 industrial C/C++ projects, 20M+ lines, 12 interviews: smells (cycle, hub, unstable dependency, god component) persist and grow; developers report ripple effects. The effect on change is interview evidence. Input: S (over releases) + K.

**Sas, Avgeriou, Pigazzini, Arcelli Fontana, J. Software: Evolution and Process 34, 2022.** [summary] doi 10.1002/smr.2398. 31 Java systems: smelly files change more often and with more churn. Correlational. Input: S + H.

## 4. Erosion and drift

**Perry & Wolf 1992, ACM SEN.** [read] Erosion is violation of the architecture; drift is insensitivity to it. https://users.ece.utexas.edu/~perry/work/papers/swa-sen.pdf
**de Silva & Balasubramaniam, JSS 85(1), 2012.** [summary] Survey of ways to minimise, prevent and repair erosion; none suffices alone.
**Li, Liang, Soliman, Avgeriou**: mapping study of 73 papers, JSEP 2022 [read] https://arxiv.org/abs/2112.10934 ; practitioner study, ICPC 2021 [read] https://arxiv.org/abs/2103.11392 (online posts, 10 survey answers, 4 interviews). Erosion is seen both as structural violation and as its effects on maintenance; causes are largely non-technical; developers usually spot it by symptoms.
**Murphy, Notkin, Sullivan, FSE 1995, reflexion models.** [summary] https://www.cs.ubc.ca/~murphy/papers/rm/fse95.html . An engineer states a high-level model and maps source to it; the tool reports agreements, divergences and absences. Input: **S + K**.

**What a tool sees without intent:** by the definition, not erosion. It sees proxies: cycles, a growing core or PC, smells, co-change between modules with no dependency, and trends of these across releases. It can infer a candidate intent (package layout, layering) and report deviation from it, but that is its assumption. I found no study measuring how well source-only proxies recover violations that architects confirm.

## 5. Co-change (logical, evolutionary coupling)

**Gall, Hajek, Jazayeri, ICSM 1998.** [read] Release history of a telecom switching system (20 releases) exposes dependencies the code does not show. Input: H. One system.
**Zimmermann, Weißgerber, Diehl, Zeller, TSE 2005.** [read, abstract] Eight projects: top three suggestions contained a correct next change location with over 70% likelihood. Finds coupling program analysis cannot. Input: H.
**D'Ambros, Lanza, Robbes, WCRE 2009.** [read] https://marcodambros.gitlab.io/publications/wcre09a.pdf . Eclipse JDT, ArgoUML, Mylyn: change coupling correlates with defects more than CK and other OO metrics, less than plain number of changes, and improves defect models. Input: H + I.
**Counter-evidence:** Amaral et al., ICSME 2020 [read, abstract]: 29 Apache Java projects, negligible-to-small correlation between co-change and defect *density*. So size and change volume matter.
**Cataldo, Mockus, Roberts, Herbsleb, TSE 35(6), 2009.** [read] https://herbsleb.org/web-pubs/pdfs/cataldo-software-2009.pdf . Two industrial projects, 154 developers: a unit rise in log logical dependencies multiplies failure odds by 2.27 in both; workflow dependencies by 2.0 and 6.5; syntactic dependencies are weak or irrelevant once the others enter. This is the strongest direct challenge to import-graph-only scoring. Input: H + I (+ S).
**Oliva & Gerosa, SBES 2011.** [summary] Structural dependencies usually do not produce co-change; the overlap is small. doi 10.1109/SBES.2011.39.
**Tornhill, hotspots** (*Your Code as a Crime Scene*) [memory]: change frequency times complexity. **Tornhill & Borg, TechDebt 2022** [read] https://arxiv.org/abs/2203.04374 : 39 proprietary codebases; low-health files have 15x more defects and 124% longer resolution. File-level code health, not architecture; vendor study. Input: S + H + I.

## 6. Socio-technical

**Conway, Datamation 14(4), 1968.** [summary] Designs copy the organisation's communication structure.
**Cataldo et al., CSCW 2006.** [read] https://herbsleb.org/web-pubs/pdfs/cataldo-identification-2006.pdf . One project, 809 modification requests: higher congruence between coordination needs (from dependencies and changes) and actual communication shortens resolution time. Input: H + I + communication logs + org data.
**Nagappan, Murphy, Basili, ICSE 2008.** [read] Windows Vista: organisational metrics predict failure-prone binaries with 86.2% precision, 84.0% recall, above churn, complexity, coverage and dependency metrics. One product. Input: H + org chart.
**Bird et al., ESEC/FSE 2011, "Don't touch my code".** [summary] Vista and Windows 7: number of minor contributors correlates with failures, also after controls; one Windows 7 post-release ownership correlation is not significant. Input: H + I.

## 7. Modularity as a graph property; recovery

**Newman Q; Mancoridis & Mitchell MQ / TurboMQ (Bunch).** [memory] Clustering objectives: dense inside, sparse between. I found no study validating Q or MQ against defects or effort (searched: "Newman modularity / MQ correlation with defects"). Input: S.
**Li, Liang, Avgeriou, Guelfi, Ampatzoglou, QoSA 2014.** [read] https://sites.uom.gr/a.ampatzoglou/public_html/papers/li2014qosa.pdf . 13 open projects: two source-only package metrics (IPCI, IPGF) correlate negatively with average components modified per commit; the other four tested do not. Small sample. Input: S.
**Candela, Bavota, Russo, Oliveto, TOSEM 2016.** [summary] 100 systems and 29 developers: cohesion and coupling alone do not explain how developers modularise. doi 10.1145/2928268.
**Garcia, Ivkovic, Medvidovic, ASE 2013** [summary] and **Lutellier et al., ICSE 2015** [read] https://www.cs.purdue.edu/homes/lintan/publications/archrec-icse15.pdf : against verified ground truths, even the best recovery techniques are inaccurate; accurate symbol dependencies help (about 7-12% on average) but accuracy stays low. Ground truth costs expert effort and, for Chromium, two years of collaboration. Input: S (+ K for truth).

## 8. Delivery outcomes

**Forsgren, Humble, Kim, *Accelerate*, 2018; State of DevOps 2017.** [summary] https://dora.dev/publications/pdf/state-of-devops-2017.pdf . Loosely coupled architecture and teams are the strongest predictor of continuous delivery. **Measure** [read, 2019 questions] https://dora.dev/research/2019/questions/ : self-reported agreement that the team can deploy on demand independently; make large design changes without creating work for, or depending on, other teams; finish work without coordinating outside the team; test without an integrated environment. Cross-sectional self-report: one respondent often rates both architecture and delivery; no code is measured. Input: **K (survey)**. A source-only graph score does not operationalise this construct.

## 9. Tests against human judgement or known refactorings (most relevant)

Positive:
- **Bouwers et al., WICSA 2011.** [read] https://ericbouwers.github.io/papers/wicsa11.pdf . Component Balance (number and size evenness of top-level components) against analysability ratings by SIG experts: Spearman rho 0.80 (p 0.0006), 14 data points from 15 systems. Input: S + K (component definition). Small; raters and authors from one firm; raters saw size data.
- **MacCormack et al. 2006.** PC fell from 17.35% to 2.78% after Mozilla's intentional modularisation. One case.
- **Mo et al. 2016.** [read] DL moves at known major refactorings and is otherwise stable; in one case it fell after a significant but incomplete refactoring. Cases chosen by the metric's authors.

Negative or mixed:
- **Nayebi, Cai, Kazman et al., 2018/2019, "Paying down architectural debt"** [read] https://arxiv.org/abs/1811.12904 . One start-up, three-month refactoring developers judged worthwhile: **PC stayed at 6%, DL went 86% to 83%** (called noise), while anti-patterns fell sharply (crossings 29 to 6, cliques 17 to 10), churn per bug went 102 to 34 lines and fix time fell 30%. System-wide scores missed it; counts of specific structures caught it. Caveats: no control, code files went from 1,713 to 711, vendor co-authors.
- **Cai et al., Google, 1,252 C++/Java projects** [read] https://par.nsf.gov/servlets/purl/10590239 . Higher PC and denser file cycles and bad inheritance go with a smaller share of code written for features versus bugs; **DL correlates with no activity measure**; package cycles show nothing significant. Effects small and correlational. The largest industrial check found.
- **Pantiuchina, Lanza, Bavota, ICSME 2018** [read] https://www.inf.usi.ch/faculty/lanza/PUBS/P/Pant2018a.pdf . 1,282 commits where developers said they improved cohesion, coupling, readability or complexity: metrics usually did not register it (coupling CBO/RFC and cohesion LCOM/C3 differences negligible). Class-level.
- **AlOmar et al., ESEM 2019** [read, partly] https://arxiv.org/abs/1907.04797 . 1,245 self-affirmed quality commits: some metrics move with the stated intent, others do not. Class-level.
- **Bavota et al., JSS 107, 2015** [summary] doi 10.1016/j.jss.2015.05.024. Three Java projects: metrics show no clear relation to where refactoring happens; 42% of refactorings touch smelly code, 7% remove the smell. Class-level.
- **Bavota et al., ICSE 2013** [summary] Developers' sense of coupling is matched better by semantic (identifier/text) coupling than by structural coupling; structural is still reasonable.
- **Paixão et al.**: developers respect cohesion/coupling in their module structure but optimising it is very disruptive (TEVC 2018, 233 releases, 10 systems) [summary]; in code review they appear more aware of architectural impact when the change improves structure (ASE 2017; the 2021 extension reports impact discussed in only 31% of cases) [summary].

**Not found:** an independent study that takes many commits developers call architectural, computes graph-level metrics (PC, DL, core size, Q) before and after, and reports the rate of agreement in direction, controlling for size. Searched: metrics before/after architectural refactoring; modularity metrics versus developer judgement. This is an open gap a tool could fill.

## What this implies for a source-only import-graph score

- Best supported ingredients: propagation (PC, core/cycle membership), and counts of specific structures (file cycles, inheritance violations). DL has supportive author evidence and one large null.
- Always report against a size-only baseline; several effects shrink or are untested against it.
- Do not claim "erosion" or "loose coupling" in the DORA sense: both need K. Co-change (H) is the cheapest next input and the one with the clearest added value.
