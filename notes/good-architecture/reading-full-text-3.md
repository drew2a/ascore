# Reading batch 3: 22 papers

Full text reached for 14, not reached for 8. "Read: full" means the text was fetched and the passages on method and results were read, not every page. For three papers the text read is another version of the same work, and each says so.

## Papers

**1. Roveda, "Identifying and Evaluating Software Architecture Erosion".** PhD thesis, University of Milano-Bicocca, 2018. https://boa.unimib.it/handle/10281/199005
Claim (abstract): architectural smells can be detected by a tool (Arcan) and weighed into a new technical-debt index. Six smells are named, one of them found from history.
Evidence: the abstract mentions machine learning on the history of many open-source projects and gives no number.
Input: source, history. Size: not stated.
ARG, C (author's own tool). Read: abstract.

**2. Colfer and Baldwin, "The mirroring hypothesis".** Industrial and Corporate Change 25(5), 2016. doi:10.1093/icc/dtw027
Claim: organisational ties tend to match technical dependencies, but not always.
Evidence: 142 studies, 68 descriptive and 74 normative. Of descriptive studies of industries and firms, 70% support mirroring strongly, 22% partly, 8% not. Of descriptive studies of open collaborative projects, mostly software, 56% do not support it. Firms that split into modules too early performed poorly.
Input: dependencies plus organisation data. Size: not applicable; findings are counted, not pooled.
SR, A. Read: full.

**3. Garcia, Krka, Mattmann, Medvidovic, "Obtaining ground-truth software architectures".** ICSE 2013. doi:10.1109/ICSE.2013.6606639
Claim: an architecture confirmed by the system's engineers can be recovered at reasonable cost.
Evidence: Bash, OODT, Hadoop, ArchStudio. Recoverers spent about 100 person-hours per system, certifiers about 7. The share of components that did not match a package or directory was 92% (Bash), 85% (Hadoop), 59% (OODT) and 33% (ArchStudio).
Input: source, documents, engineers. Size: not applicable.
CASE, B. Read: full.

**4. Oliveira, Freitas, Bonifácio, Pinto, Lo, "Finding needles in a haystack".** JSS 158, 2019. doi:10.1016/j.jss.2019.110420
Claim: moving methods and fields according to fine-grained co-change removes "evolutionary smells" and beats other recommenders on coupling.
Evidence: 49 Java projects, 610 smells, 56 recommendations on 18 systems, no new static dependencies. In three proprietary systems developers accepted about 33% of this tool's recommendations, a rate the authors call similar to other tools.
Input: source, history. Size: not examined.
ARG (tool description), C (authors' tool, outcome inside the measure). Read: full.

**5. Macia, Garcia, Popescu, Garcia, Medvidovic, von Staa, "Are automatically-detected code anomalies relevant to architectural modularity?"** AOSD 2012. doi:10.1145/2162049.2162069
Read as chapter 5 of Macia's PUC-Rio thesis, which says it was published as this paper: https://www.maxwell.vrac.puc-rio.br/23946/23946_6.PDF
Claim: metric-based code-smell detectors do not find the anomalies that matter to architecture.
Evidence: five systems, 38 versions. Over half of detected anomalies were unrelated to architectural problems. About 41% of the anomalies tied to violations that architects and developers confirmed were detected.
Input: source, architects. Size: not controlled.
CASE, C (no size control). Read: full (thesis chapter).

**6. Macia, Arcoverde, Garcia, Chavez, von Staa, "On the relevance of code anomalies for identifying architecture degradation symptoms".** CSMR 2012. doi:10.1109/CSMR.2012.35
Read as chapter 4 of the same thesis: https://www.maxwell.vrac.puc-rio.br/23946/23946_5.PDF
Claim: anomalous code is often where architecture degrades, but no smell type is a reliable sign in every system.
Evidence: six systems, 40 versions, nearly 2,100 anomalous elements. Up to 70 to 86% of architecture problems were linked to anomalies. About 66% of refactorings did not fix the architecturally relevant ones.
Input: source, history, architects. Size: not controlled.
CASE, C (no size control). Read: full (thesis chapter).

**7. Eick, Graves, Karr, Marron, Mockus, "Does code decay?"** IEEE TSE 27(1), 2001. doi:10.1109/32.895984. Read as NISS technical report 81, 1998.
Claim: code becomes harder to change; the evidence is mixed but persuasive.
Evidence: one telephone switch, 15 years, about 100 million lines of source. The chance that a change touches more than one file rose from under 2% (1989) to over 5% (1996). Given size and time of past changes, module size and complexity did not improve fault prediction. Changing together with many other modules did not add to fault potential.
Input: history. Size: controlled; change history beat it.
CASE, C (one system). Read: full (report version).

**8. Zazworka, Vetrò, Izurieta, Wong, Cai, Seaman, Shull, "Comparing four approaches for technical debt identification".** Software Quality Journal 22(3), 403-426. doi:10.1007/s11219-013-9200-8
Claim: modularity violations, pattern grime, code smells and static-analysis issues point to different classes.
Evidence (from search-result summaries of the abstract, not the publisher's record): 13 versions of Hadoop. Little overlap; dispersed coupling and modularity violations sit in more defect-prone classes. No effect sizes seen.
Input: source, history. Size: not known.
CASE, C (one system). Read: abstract (second hand).

**9. Bird, Nagappan, Gall, Murphy, Devanbu, "Putting it all together".** ISSRE 2009. doi:10.1109/ISSRE.2009.17
Claim: a network joining dependencies and who changed what predicts failure-prone components better than either network alone.
Evidence: Windows Vista and six Eclipse releases. Precision and recall as high as 85%. In Eclipse after release 2.0 the F-score gain exceeds 8% in the random-split tests; release 2.0 is the exception. The network measures correlate with failures much more than lines of code or cyclomatic complexity.
Input: source dependencies, history. Size: not controlled in the models.
CASE, C (no size control). Read: full.

**10. Feng, Cai, Kazman, Cui, Liu, Fang, "Active hotspot".** ASE 2019. doi:10.1109/ASE.2019.00095
Claim: files linked through recent issue fixes form a few persistent hotspots that flag trouble early.
Evidence: 21 Apache projects. On the example shown (Tika), precision for files later fixed twice was 44.1% for hotspots, 5 to 19% for five static or mixed tools. The number of files flagged by static tools grew with size (Designite correlation 0.83 with lines). Unstable interfaces seen 25 months earlier than by DV8.
Input: source, history, issue tracker. Size: not controlled for the outcome.
MULTI, C (authors' own method). Read: full.

**11. Mo, Cai, Kazman, Feng, "Assessing an architecture's ability to support feature evolution".** ICPC 2018. doi:10.1145/3196321.3196346
Claim: a history-based "feature decoupling level" measures how independently features change.
Evidence (abstract): 17 open-source projects. Files within a feature space change together; the measure correlates highly with the structural decoupling level over history, though the two can disagree over short periods.
Input: history, feature records, source. Size: not stated. No defect or effort outcome in the abstract.
MULTI, C (authors' measure). Read: abstract.

**12. Jaafar, Guéhéneuc, Hamel, Khomh, Zulkernine, "Evaluating the impact of design pattern and anti-pattern dependencies on changes and faults".** Empirical Software Engineering 21(3). doi:10.1007/s10664-015-9361-0. Read as the authors' manuscript of November 2014.
Claim: classes that depend on anti-pattern classes are more fault-prone.
Evidence: ArgoUML, JFreeChart, XercesJ, 39 releases. Odds of a fault about twice as high. Design-pattern dependencies gave no consistent result. Adding the dependencies to a model with size and complexity did not improve prediction consistently.
Input: source, history. Size: only partly controlled.
CASE, C (no size control in the main odds ratios). Read: full.

**13. Cui, Fan, Chen, Cai, Zheng, Yang, Liu, "Towards characterizing bug fixes through dependency-level changes".** Science China Information Sciences 65, 2022. doi:10.1007/s11432-020-3317-2
Claim: many bug fixes change dependencies, and they cost more.
Evidence: 157 Apache Java projects, 140,456 bugs, 182,621 fix commits. 30% of fixes, covering 33% of bugs, change dependencies. Files patched that way are 61.3% of patched files, with 30.7% higher fix frequency and 26.1% higher churn.
Input: source, history, issue tracker. Size: not controlled.
MULTI, C (no size control). Read: full.

**14. Le and Medvidovic, "Architectural-based speculative analysis to predict bugs in a software system".** ICSE 2016 companion, 807-810. doi:10.1145/2889160.2889260
Claim (abstract): architecture and code smells, combined with past bugs, could predict future problems, particularly bugs.
Evidence: a research plan; the abstract reports no result.
Input: source, issue tracker. Size: not stated.
ARG, C. Read: abstract.

**15. Fang, Cai, Kazman, Lefever, "Identifying anti-patterns in distributed systems with heterogeneous dependencies".** ICSA companion 2023, 116-120. doi:10.1109/ICSA-C57050.2023.00035
Claim (abstract): monolith anti-patterns do not carry over to distributed systems; explicit and implicit dependencies allow new ones.
Evidence: preliminary; two systems, three new and three revised anti-patterns, two confirmed as real problems that other approaches miss.
Input: source and other service dependencies. Size: not stated.
CASE, C (authors' method). Read: abstract.

**16. Zhan, Mo, Wang, Jiang, "Identifying and analyzing history-based architecture hotspots".** Automated Software Engineering 33, 2026. doi:10.1007/s10515-026-00652-7
Claim (search-result summary of the abstract): hotspots combining co-change and architecture contribute significantly to bug-proneness and mostly persist.
Evidence: ten long-lived projects; no numbers seen.
Input: source, history. Size: not known.
MULTI, C (outcome partly inside the measure). Read: abstract (second hand).

**17. Kouroshfar, "An empirical study of the interplay between architecture and software quality using evolutionary history".** PhD dissertation, George Mason University, 2016. doi:10.13021/mars/4968
Claim (abstract): bad architecture can lower quality; co-change history shows its effect.
The dissertation was not reached. Its first study appears as Kouroshfar et al., MSR 2015 (https://seal.ics.uci.edu/publications/2015MSR.pdf), already in the note and read here: cross-module co-changes correlate with defects more than within-module ones, lines of code controlled. With top-level packages as modules this failed in two systems, OpenJPA and Camel.
CASE, B (for the MSR paper). Read: abstract (dissertation), full (MSR paper).

**18. Lee, Wong, Li, Chu, "Software fault-proneness analysis based on composite developer-module networks".** IEEE Access 9, 2021. doi:10.1109/ACCESS.2021.3128438
Claim (abstract): certain sub-graphs of a network of developers and modules are more fault-prone, and more complex ones more so.
Evidence: the abstract names no systems and no numbers.
Input: source, history. Size: not stated.
CASE (system count unknown), C (no numbers to check). Read: abstract.

**19. Revelle, Gethers, Poshyvanyk, "Using structural and textual information to capture feature coupling".** Empirical Software Engineering 16(6), 2011. doi:10.1007/s10664-011-9159-7
Claim: coupling between features, from calls and vocabulary, relates to faults, impact analysis and developers' judgement.
Evidence: dbViz (12,700 lines) and Rhino for faults: Spearman up to 0.52 and 0.62. A distance measure scored 0.02 and 0.05. Agreement with developers' ratings 0.404.
Input: source, feature-to-code mappings, bug data. Size: no control seen in the passages read.
CASE, C (no size control). Read: full.

**20. Wong, Cai, Kim, Dalton, "Detecting software modularity violations".** ICSE 2011. doi:10.1145/1985793.1985850
Claim: files that change together although the modular structure says they should not are real design problems.
Evidence: 15 releases of Hadoop Common, 10 of Eclipse JDT. Confirmed later by refactoring or developer notice: 152 violations (66%) in Hadoop, 161 of 399 (40%) in JDT, both counted as lower bounds.
Input: source, history, issue records. Size: not applicable to the precision figure.
CASE, C (authors' tool, partly manual confirmation by authors). Read: full.

**21. Sangal, Jordan, Sinha, Jackson, "Using dependency models to manage complex software architecture".** OOPSLA 2005. doi:10.1145/1094811.1094824
Claim: a dependency structure matrix with design rules shows the architecture and keeps code conforming to it.
Evidence: a tool (LDM) with a case study of one system, Haystack; no outcome measured.
Input: source, plus the architect's grouping and rules. Size: not applicable.
ARG, C (tool description; two authors sell the tool). Read: full.

**22. Parnas, "Software aging".** ICSE 1994, invited talk. doi:10.1109/ICSE.1994.296790
Claim: software ages in two ways: it is not changed to meet new needs, or it is changed by people who do not understand the design concept, which degrades the structure. Aging cannot be prevented, only slowed, through design for change, documentation and review.
Evidence: argument and experience; no data.
Input: none. Size: it notes that old software grows, because adding code is easier than changing it.
ARG, C. Read: full.

## What the note must change

1. **Section 6:** "We found no study of how well such stand-ins find the violations that architects confirm."
Too strong. Macia et al. (AOSD 2012) measured it for code-smell detectors.
Corrected: "For code smells found by metrics, one study of five systems had architects confirm the problems: over half of the detected smells were unrelated to them, and about 41% of the smells tied to violations were detected (Macia and others 2012, no size control). We found no such study for cycles or other measures of the graph."

2. **Short answer:** "The only reviews of many studies are about the metrics of classes, and they say that change history predicts faults better than structure does."
Wrong: Colfer and Baldwin (2016) review 142 studies on mirroring (the note's register also already lists reviews on other subjects).
Corrected: "No review we found pools the effect of a measure of the whole graph. The review of class metrics says that change history predicts faults better than structure does."
Add the paper to the register as SR, A, and update the count of level A rows.

3. **Section 7,** after the matched-pairs finding, which is incomplete without it. Add: "A review of 142 studies found mirroring common in firms and industries (70% of descriptive studies support it strongly) but not in open collaborative projects, mostly software, where 56% of descriptive studies do not (Colfer and Baldwin 2016)."

4. **Table "What ascore covers", Modularity row:** "It is a stand-in for meaning 4 with no outcome behind it."
Incomplete: the folder tree it is computed over is often not the architecture.
Corrected: "It is a stand-in for meaning 4 with no outcome behind it, and its folders may not be the system's components: in four systems whose engineers confirmed the architecture, 33% to 92% of components did not match a package or directory (Garcia and others 2013)."

5. **"What history knows":** "co-changes that cross the border between modules went with more defects than co-changes inside one module, and the effect held with lines of code controlled."
Too strong without its condition (Kouroshfar and others 2015, the MSR form of paper 17).
Corrected: add "It held under recovered modules and fine-grained packages, but not under top-level packages in two of the systems, OpenJPA and Camel."

6. **"What could be measured next", item 6:** "It has the best outcome evidence of any candidate"
Incomplete: Eick and others (2001) found a counter-result. Add to "What history knows": "In 15 years of one telephone switch, changing together with many other modules added nothing to a module's fault potential once its own change history was known (Eick and others)."

7. **"What history knows":** "This is the plainest challenge to scoring an import graph alone. Where the two were compared, history did better."
Incomplete: Bird and others (2009) joined them. Add: "On Windows Vista and Eclipse, a network joining dependencies with who changed what did as well as or better than either alone (no size control)."

8. **Section 5,** finding the note lacks. Add: "In a study of 21 Apache projects, the number of files flagged by smell detectors that read the source grew with project size; in the example project shown, five existing tools had a precision of 5% to 19% for later bug-prone files, against 44% for the authors' history-based method (Feng and others 2019)."

## Full text not reached

1. Roveda thesis: https://boa.unimib.it/handle/10281/199005 (the repository serves a bot check; a person can download it in a browser).
2. Zazworka and others: https://doi.org/10.1007/s11219-013-9200-8 (author copy at https://iris.polito.it/handle/11583/2506360, behind a bot check).
3. Mo and others, ICPC 2018: https://doi.org/10.1145/3196321.3196346
4. Le and Medvidovic: https://doi.org/10.1145/2889160.2889260
5. Fang and others: https://doi.org/10.1109/ICSA-C57050.2023.00035
6. Zhan and others: https://doi.org/10.1007/s10515-026-00652-7
7. Kouroshfar dissertation: https://doi.org/10.13021/mars/4968 (repository returned errors).
8. Lee and others: https://doi.org/10.1109/ACCESS.2021.3128438 (open access, but IEEE refused the automated fetch).
