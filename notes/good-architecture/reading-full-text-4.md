# Reading batch 4

Grades are design / level. "Full" means the parts that carry the method and the results were read.

## Cycles

**1. Feng, Mo. Fine-grained analysis of dependency cycles among classes.** *J. Software: Evolution and Process* 35(1), 2022. https://doi.org/10.1002/smr.2496
Claim: cycles change in patterns, and developers break some shapes in recurring ways. Evidence: 18 open-source projects, commit by commit; 28.4% of cycles kept changing (merging, breaking, forming, vanishing); star and circle shapes tend to keep their shape. Input: source, git history. Size: no outcome measured.
MULTI / B. Read: abstract.

**2. Al-Mutawa, Dietrich, Marsland, McCartin. On the Shape of Circular Dependencies in Java Programs.** ASWEC 2014. https://doi.org/10.1109/aswec.2014.15
Claim: not all cycles are equally harmful. Evidence: the Qualitas Corpus (the first author's thesis on the subject reports 103 Java systems); most package cycles are "package local", inside one branch of the package tree around a parent package. Harm was not measured; the authors lean on earlier work for "may not be critical". Input: source. Size: no outcome.
MULTI / B. Read: abstract.

**3. Oyetoyan, Cruzes, Conradi. Transition and defect patterns of components in dependency cycles.** CSMR-WCRE 2014. https://doi.org/10.1109/CSMR-WCRE.2014.6747180 (read as paper P5 of Oyetoyan's thesis, NTNU 2015)
Claim: components that stay in cycles turn defective more often. Evidence: Eclipse, ActiveMQ, CXF, one industrial system. Clean-to-defective, in cycle against out: 12.5/3.2, 4.98/0.82, 5.94/3.14 (not significant), 4.42/0.84 percent. Over 99% of in-cycle components were still in a cycle at the next release. Too few left to test whether leaving helps. Input: source, releases, tracker. Size: not controlled; in-cycle code also grew more.
CASE / C (no size control). Read: full.

**4. Oyetoyan, Cruzes, Thurmann-Nielsen. A decision support system to refactor class cycles.** ICSME 2015. https://doi.org/10.1109/ICSM.2015.7332469 (read as paper P7 of the thesis)
Claim: a metric built on class reachability, and a tool, find cheaper places to cut large class cycles. Evidence: simulated refactorings on 15 applications, with four case studies; edges to refactor fell by up to 66% in the best cases, and in some applications not at all or slightly the wrong way; one industrial engineer interviewed. No defect or effort outcome. Input: source (bytecode or C#), developer choices.
ARG / C. Read: full.

**5. Pandini, Goknil, Shivashankar, Tverdal, Nguyen, Videsjorden, Arcelli Fontana, Martini. Refactoring architectural smells with large language models: cyclic dependencies.** *Empirical Software Engineering* 32, article 47. Published online 2026. https://doi.org/10.1007/s10664-026-10939-8
Claim: detailed prompts and retrieval give better cycle-breaking advice; larger cycles are hard. Evidence: ratings by students and developers (the abstract says 10 and 7) on Java, C# and Python projects; 73% preferred retrieval-augmented answers. Practitioners judged several C# cycles intentional. No change was measured for defects or effort. Input: source, detector output, human judgement.
ARG / C (opinion). Read: full.

## Refactoring

**6. Stroggylos, Spinellis. Refactoring: Does It Improve Software Quality?** WoSQ 2007. https://doi.org/10.1109/WOSQ.2007.11
Claim: class metrics often get worse after refactoring. Evidence: commits marked as refactoring in Log4J (16 revision pairs), MySQL Connector/J (8) and Hibernate Core (30), plus two releases of Apache httpd. Hibernate: lack of cohesion +17.9%, afferent coupling +15.6% on average. Connector/J did not agree with Log4J; most httpd modules improved. The authors call the sample small. Input: source, commit logs. Size: no outcome.
CASE / B. Read: full.

**7. Lippert, Roock. Refactoring in Large Software Projects.** Wiley, 2006. ISBN 978-0-470-85892-9
A practitioners' book on large restructurings, from the authors' project experience. Publisher and catalogue descriptions only; no finding is taken from it.
ARG / C. Read: abstract.

## Defect and effort prediction

**8. Ma, Chen, Yang, Zhou, Xu. Empirical analysis of network measures for effort-aware fault-proneness prediction.** *Information and Software Technology* 69, 2016 (online 2015). https://doi.org/10.1016/j.infsof.2015.09.001
Claim: network measures of the dependency graph help within a project, not across. Evidence: several releases of 11 open-source projects; most measures are positively related to fault-proneness, few notably; almost no gain over code metrics across projects; gains in most cases within a project. Input: source, defect data. Size: the effort-aware setting counts inspection effort; control not verified.
MULTI / B. Read: abstract (and the authors' repository summary).

**9. Shin, Bell, Ostrand, Weyuker. Does calling structure information improve the accuracy of fault prediction?** MSR 2009. https://doi.org/10.1109/MSR.2009.5069481
Claim: call structure adds little once history is known. Evidence: one industrial system; call structure gave a noticeable gain over other code attributes alone, but only a marginal gain over the best model with history; history plus non-call code attributes beat call plus non-call code attributes. Input: source, fault and change history. Size: lines of code are among the baseline attributes.
CASE / C (one system). Read: abstract.

**10. Bacchelli, D'Ambros, Lanza. Are Popular Classes More Defect Prone?** FASE 2010. https://doi.org/10.1007/978-3-642-12029-9_5
"Popular" means discussed in developer e-mail, not imported by many. Evidence: Equinox, Jackrabbit, Lucene, Maven. Rank correlation with defects .42 to .53 in three, .23 in Jackrabbit. Lines of code did better in Equinox and Jackrabbit, worse in Lucene. Added to source metrics, popularity raised rank correlation 15% on average and lowered it in Jackrabbit. Input: source, mailing lists, tracker. Size: in the source-metric baseline.
CASE / B. Read: full.

**11. Binkley, Schach. Validation of the coupling dependency metric as a predictor of run-time failures and maintenance measures.** ICSE 1998. https://doi.org/10.1109/ICSE.1998.671604
Claim: their coupling metric beats many others. Evidence: four case studies in COBOL, C, C++ and Java; run-time failures in one, maintenance measures in three. No numbers in the abstract. Input: source or design, failure and maintenance records. Size: not stated.
CASE / B (size control not verified). Read: abstract.

**12. Majumder, Mody, Menzies. Revisiting process versus product metrics: a large scale analysis.** *Empirical Software Engineering* 27, 2022. https://doi.org/10.1007/s10664-021-10068-4, https://arxiv.org/abs/2008.09569
Claim: history predicts defects far better than code metrics. Evidence: 700 Java projects, 722,471 commits; median AUC 95% against 54%, recall 98% against 44%. Adding code metrics to history did not help. On the effort-aware measure Popt20, counted in lines, there was no significant difference. Defects are labelled by keywords in commit messages. Input: source, git history. Size: only through effort-aware measures.
MULTI / B. Read: full.

**13. Chowdhury, Holmes, Zaidman, Kazman. Revisiting the debate: Are code metrics useful for measuring maintenance effort?** *Empirical Software Engineering* 27, 2022. https://doi.org/10.1007/s10664-022-10193-8
Claim: method metrics keep some value after size, depending on context. Evidence: about 730,000 Java methods, 47 projects. All seven metrics correlate with change-proneness, and with size. Dividing a metric by lines of code does not remove size: some normalized values then correlate negatively with it. Regression with size as a second variable still finds the metrics useful, less so for large methods. Input: source, git history. Size: the subject.
MULTI / B. Read: full (author preprint).

**14. Ouellet, Badri. Combining object-oriented metrics and centrality measures to predict faults.** *J. Software: Evolution and Process* 36, 2024 (online 2023). https://doi.org/10.1002/smr.2548
Claim: graph centrality adds information to class metrics. Evidence: five Java systems, 20 versions; the combined set did better than class metrics alone for fault-prone classes and fault counts, also on the next version and across systems; no evidence either way for severe faults, on one system's data. Input: source, fault data. Size: class size metrics are in the baseline set.
CASE / B. Read: full.

## Reviews

**15. Tiwari, Rathore. Coupling and Cohesion Metrics for Object-Oriented Software: A Systematic Mapping Study.** ISEC 2018. https://doi.org/10.1145/3172871.3172878
137 papers mapped into how the metrics evolved, research type, contribution and context. It finds the metrics widely advocated, but their context of use poorly reported and their definitions read in several ways. The abstract pools no effect. Input: none. Size: not addressed in the abstract.
SR / A; maps, pools no effect. Read: abstract.

**16. Isong, Ekabua. A systematic review of the empirical validation of object-oriented metrics towards fault-proneness prediction.** *IJSEKE* 23(10), 2013. https://doi.org/10.1142/S0218194013500484
Claim: coupling, complexity and size predict faulty classes. Evidence: 29 studies of the Chidamber and Kemerer metrics plus lines of code. The abstract gives no pooled effect size and says nothing about confounding by size or about history metrics. Input: source, fault data.
SR / A. Read: abstract.

## Size, concerns, evolution

**17. Bian, Parande, Koru, Zhao. Testing the theory of relative dependency from an evolutionary perspective.** *J. Software: Evolution and Process* 28(5), 2016. https://doi.org/10.1002/smr.1774
Claim: smaller modules have more dependencies per line, at every age, and more so where refactoring is continuous. Evidence: consecutive releases of "a number of" products; no count or effect size in the abstract. No outcome measured here; the defect link is cited from earlier work. Input: source, releases.
CASE / B (number of products not seen). Read: abstract.

**18. Eaddy, Zimmermann, Sherwood, Garg, Murphy, Nagappan, Aho. Do Crosscutting Concerns Cause Defects?** *IEEE TSE* 34(4), 2008. https://doi.org/10.1109/TSE.2008.36
Claim: the more scattered a concern, the more defects. Evidence: Mylyn-Bugzilla, Rhino, iBATIS; rank correlations .29 to .74; size of the concern .77, .90, .53. Scattering still explained variance after size in stepwise regression, little in two systems; in Rhino size dropped out. Input: source, tracker, concerns mapped by hand. Size: controlled.
CASE / B. Read: full.

**19. Cataldo, Nambiar. The impact of geographic distribution and the nature of technical coupling on the quality of global software development projects.** *J. Software: Evolution and Process* 24(2), 2012. https://doi.org/10.1002/smr.477
Claim: both distribution and coupling affect quality. Evidence: 189 projects in one multinational organisation; logical (co-change) dependencies between components mattered significantly more than syntactic ones; uneven spread of developers across sites went with more defects. No effect sizes in the abstract. Input: source, history, tracker, staff locations. Size: not stated.
MULTI / C (one company). Read: abstract.

**20. Vasa. Growth and Change Dynamics in Open Source Software Systems.** PhD thesis, Swinburne, 2010. https://doi.org/10.25916/sut.26289748
Claim: classes that many others use gain more users and change more. Evidence: 40 Java systems, over 1,000 releases; each extra incoming dependency multiplied the odds that a class is ever modified by 1.029 (95% interval 1.026 to 1.032). The author finds popularity is not a simple function of a class's size. No defects. Input: compiled releases. Size: not controlled in that regression.
MULTI / C (no size control). Read: full (chapters on change and conclusions).

**21. Navas-Sú, González-Torres. Measuring Indirect Coupling Complexity of Software Systems.** CONISOFT 2022. https://doi.org/10.1109/conisoft55708.2022.00029
Claim: metrics over indirect call dependencies show hidden complexity. The conference paper was not reached. The authors' longer article (*Proc. ISP RAS* 35(6), 2023, https://doi.org/10.15514/ispras-2023-35(6)-3) was read: metrics checked against measurement-theory properties and rank-correlated with direct metrics on six industrial and five open-source C# systems. No defect or effort outcome. Input: source.
ARG / C. Read: abstract (conference), full (article).

**22. Zhang, Cheung, Chen, Zhou, Luo. File-level socio-technical congruence and its relationship with bug proneness in OSS projects.** *J. Systems and Software* 156, 2019. https://doi.org/10.1016/j.jss.2019.05.030
Claim: missing contacts between developers of dependent files track bug proneness better than the usual congruence score. Evidence: five open-source projects. No numbers seen. Input: source, history, developer communication, tracker. Size: not seen.
CASE / B (size control not verified). Read: abstract (as summarised from the university portal).

**23. Liu, Lefever, Han, Cai. Prevalence and severity of design anti-patterns in open source programs.** *Information and Software Technology* 170, 2024. https://doi.org/10.1016/j.infsof.2024.107429
Claim: anti-patterns are nearly universal; many are cheap. Evidence: 1,717 Java, C/C++ and Python projects. Median share of files and of one-year churn: file-level cliques 6.31% and 7.98%; package cycles 27.78% and 26.06%; unhealthy inheritance 20.50% and 25.89%; crossing 4.29% and 17.79%; unstable interface 7.10% and 36.88%; co-change violations 10.30% and 68.27%. Input: source, git history. Size: not controlled.
MULTI / C (authors' tool, DV8; the costly patterns are detected from churn history). Read: full.

## Full text not reached

- Feng, Mo 2022: https://doi.org/10.1002/smr.2496
- Al-Mutawa and others 2014: https://doi.org/10.1109/aswec.2014.15
- Lippert, Roock 2006 (book): ISBN 978-0-470-85892-9
- Ma and others 2016: https://doi.org/10.1016/j.infsof.2015.09.001
- Shin and others 2009: https://doi.org/10.1109/MSR.2009.5069481 (the 2012 journal version, https://doi.org/10.1007/s10664-011-9165-9, is listed as open in DiVA; the server was down)
- Binkley, Schach 1998: https://doi.org/10.1109/ICSE.1998.671604
- Tiwari, Rathore 2018: https://doi.org/10.1145/3172871.3172878
- Isong, Ekabua 2013: https://doi.org/10.1142/S0218194013500484
- Bian and others 2016: https://doi.org/10.1002/smr.1774
- Cataldo, Nambiar 2012: https://doi.org/10.1002/smr.477
- Navas-Sú, González-Torres 2022: https://doi.org/10.1109/conisoft55708.2022.00029
- Zhang and others 2019: https://doi.org/10.1016/j.jss.2019.05.030 (the publisher asked for a CAPTCHA; a person can open it)

## What the note must change

1. **Cycles, wrong.** "between 0% and 0.59% of the components in a cycle ever left one." The figure is per step between releases, not "ever" (Oyetoyan and others 2014, in the thesis). Corrected: "from one release to the next, only 0% to 0.59% of the components in a cycle left it."

2. **Cycles, missing.** Add after that sentence: "In the same four systems, clean components that stayed in a cycle turned defective more often than clean ones outside (significantly in three of four, for example 12.5% against 3.2% in Eclipse), with size not controlled." (Oyetoyan and others 2014.)

3. **What ascore covers, Acyclicity, incomplete.** "Cycles go with failures and fix work in Windows and at Google. Cycles between packages showed nothing in the one large study that looked." A larger study now bears on cost (Liu and others 2024). Corrected: "...at Google. In 1,717 projects, files in file-level cycles drew a share of change close to their share of files (medians 7.98% and 6.31%), and so did files in package cycles (26.06% and 27.78%); size was not controlled and the outcome is churn, not defects." Also add the study to section 5 and the register (MULTI, C, authors' tool).

4. **Propagation at Google, too strong without a caveat.** "The cycles counted only when taken per line of code, not per file." Dividing by lines does not remove size; the normalized value can still correlate with size, in either direction (Chowdhury and others 2022, on method metrics). Add: "Dividing by lines of code is not by itself a control for size."

5. **Short answer, too strong.** "The only reviews of many studies are about the metrics of classes, and they say that change history predicts faults better than structure does." Isong and Ekabua 2013 is such a review and its abstract says coupling, complexity and size predict faults, nothing about history; Tiwari and Rathore 2018 pools no effect. Corrected: "The reviews we found that link structure to faults are about the metrics of classes. One of them finds that change history seems to do better than static measures after release, and a study of 700 projects finds the same by a wide margin."

6. **What history knows, too strong.** "Where the two were compared, history did better." In the largest comparison the lead held on recall and AUC (95% against 54%) and disappeared on an effort-aware measure counted in lines (Majumder and others 2022). Corrected: "Where the two were compared, history did better, though in 700 projects the lead vanished when effort to inspect the code was counted." That study compares file metrics, not co-change with imports, and belongs in the register (MULTI, B).

7. **Imports as a predictor, missing.** Add beside Gong and others: "In 11 projects, network measures added almost nothing to code metrics across projects and something within a project (Ma and others 2016, abstract), and in one industrial system call structure added only marginally once history was known (Shin and others 2009, abstract)."

8. **Tests against known refactorings, inaccurate.** "Stroggylos and Spinellis (2007, WoSQ, full) found the same on commits marked as refactoring in four projects: several class metrics got worse." Three projects were studied through marked commits; the fourth compared two releases. Results were mixed, and these are class metrics, not Paixão's package measures. Corrected: "...found class metrics worse on average after refactoring commits in two of three Java libraries, with the third not agreeing; a comparison of two Apache httpd releases was mixed." In the register, "C; class level" is not one of the note's reasons for lowering; by its own rules the row is B.

9. **What an import graph cannot show, missing.** Add a row: "A concern spread over many files | No edge says which files serve one purpose; in three Java systems scattering went with defects beyond size (Eaddy and others 2008) | A person mapping concerns to code."
