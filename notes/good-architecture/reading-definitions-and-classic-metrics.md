# "Good architecture": definitions and classic structural metrics

Status labels: **[read]** = full text checked; **[abstract]** = abstract, publisher record or search-result summary only; **[memory]** = from memory, not verified.

## 0. Bottom line

There are three different meanings of "good", and they carry different evidence:

1. **Fit to stated quality requirements** (SEI): relative to stakeholders; cannot be computed from source alone.
2. **A list of desirable properties** (ISO 25010): a taxonomy with no measurement method.
3. **Structural properties** (Parnas, coupling/cohesion, Martin, cycles, layers): measurable, with correlational evidence that is heavily entangled with size.

## 1. ISO/IEC 25010

**ISO/IEC 25010:2011 and :2023**, product quality model. https://www.iso.org/standard/78176.html
- Claim: maintainability comprises modularity, reusability, analysability, modifiability, testability. The 2023 edition has nine characteristics and keeps these five; portability became flexibility. Modularity was new in 2011 relative to ISO 9126. **[abstract]** (secondary summaries; standard text not read).
- Evidence: the standard gives no measurement method, so validation depends on someone's metrics. No study was found that tests the five sub-characteristics separately against defects or effort.

**Bijlsma, Ferreira, Luijten, Visser**, 2012, *Software Quality Journal* 20(2):265-285. https://dblp.org/rec/journals/sqj/BijlsmaFLV12.html **[abstract]**
- Claim: the SIG model's maintainability ratings (mapped onto ISO 9126, the predecessor) go with faster issue resolution; all but one of its metrics correlate significantly with defect and/or enhancement resolution speed. Open-source systems.
- Objections: authors are tied to the company that sells the model; resolution time (issue open) is a loose proxy; number of systems and effect sizes not checked here.

## 2. SEI: scenarios and ATAM

**Kazman, Klein, Clements**, 2000, CMU/SEI-2000-TR-004, *ATAM*. https://www.sei.cmu.edu/documents/629/2000_005_001_13706.pdf **[read]**
- Claim: "The purpose of the ATAM is to assess the consequences of architectural decisions in light of quality attribute requirements." It is a risk-identification method. "Good" is therefore fit to requirements, elicited as scenarios, with trade-offs; not an absolute property.

**Bass, Clements, Kazman**, *Software Architecture in Practice* (4th ed. 2021). **[memory]**
- Claim: architectures are not inherently good or bad, only more or less fit for a purpose. Modifiability tactics: reduce coupling (encapsulate, use an intermediary, restrict dependencies, refactor, abstract common services), increase cohesion, reduce module size, defer binding.

**Bass, Nord, Wood, Zubrow**, 2006, CMU/SEI-2006-TR-012. https://www.sei.cmu.edu/documents/771/2006_005_001_14783.pdf **[read]**
- 18 ATAM reports, 99 risk themes: 57 risks of omission, 25 of commission. No discernible link between business goals or domain and risk themes. This describes what evaluations find, not whether they improve outcomes.

**Nord, Bergey, Blanchette, Klein**, 2009, CMU/SEI-2009-SR-007. https://www.sei.cmu.edu/library/impact-of-army-architecture-evaluations/ **[abstract]**
- ATAMs and workshops in Army programs (briefing: 12 programs) were "generally beneficial". Self-assessment by the method's owner, no control group.
- No controlled study of ATAM's effect on defects or cost of change was found.

## 3. Information hiding

**Parnas**, 1972, *CACM* 15(12). https://doi.org/10.1145/361598.361623 **[read]**
- Claim: do not decompose along the flowchart; list difficult or likely-to-change design decisions and let each module hide one. Expected benefits: changeability, independent development, comprehensibility.
- Evidence in the paper: an argument on one example (KWIC). No measurement.

**Sullivan, Griswold, Cai, Hallen**, 2001, ESEC/FSE. https://doi.org/10.1145/503209.503224 **[abstract]**
- Design structure matrices and option values agree with Parnas on KWIC. A model, not a test on change histories.

**Korson, Vaishnavi**, 1986, *Empirical Studies of Programmers*. https://shape-of-code.com/2019/02/28/modular-vs-monolithic-programs-a-big-performance-difference/ **[abstract]** (secondary)
- Small experiments (programs of about 900 lines): some modification tasks were much faster on the modular version. A later partial replication (Daly et al.) found no comparably large effect.
- No large-scale field test of "hide likely-to-change decisions" was found; the decisions and their likelihood of change are not visible in an import graph.

## 4. Coupling, cohesion, CK metrics

**Stevens, Myers, Constantine**, 1974, *IBM Systems Journal* 13(2). https://doi.org/10.1147/sj.132.0115 **[memory]**
- Claim: low coupling between modules and high cohesion within them reduce the cost of building and changing programs. Design argument, no data.

**Chidamber, Kemerer**, 1994, *IEEE TSE* 20(6). https://doi.org/10.1109/32.295895 **[memory]**
- Six class metrics: WMC, DIT, NOC, CBO, RFC, LCOM. Definitions, not outcome validation.

**Basili, Briand, Melo**, 1996, *IEEE TSE* 22(10). https://www.cs.umd.edu/~basili/publications/technical/T102.pdf **[read]**
- 8 student C++ systems on identical requirements, 180 classes. DIT, RFC, NOC, CBO significantly associated with fault-proneness, WMC weakly; NOC in the opposite direction to the hypothesis; LCOM not significant. They predicted better than code metrics.
- Objections: students; small; size not controlled in the metric models.

**Briand, Wüst, Daly, Porter** 2000, *JSS* 51:245-273; **Briand, Wüst, Lounis** 2001, *EMSE* 6(1). https://doi.org/10.1023/A:1009815306478 **[abstract]**
- Coupling through method invocations is the main driver of fault-proneness across student and industrial systems; models do not transfer as universal laws. Size handling not checked.

**El Emam, Benlarbi, Goel, Rai**, 2001, *IEEE TSE* 27(7):630-650. https://doi.org/10.1109/32.935855 **[abstract]**, result confirmed via two later papers **[read]**
- One telecom C++ framework, 174 classes. Before controlling for size, results resemble earlier validations; after controlling, the metric-fault associations disappear.
- Objections: **Evanco** 2003 (*IEEE TSE* 29(7):670-672) argued that adding size to the model this way is mis-specified. **[abstract]**

**Subramanyam, Krishnan**, 2003, *IEEE TSE* 29(4):297-310. https://doi.org/10.1109/TSE.2003.1191795 **[abstract]**
- Industrial C++ and Java: a CK subset (WMC, CBO, DIT) stays significantly associated with defects after controlling for size. Per Radjenović, the extra effect beyond size exists but size explains much. Effects differ by language **[memory]**.

**Zhou, Xu, Leung, Chen**, 2014, *ACM TOSEM* 23(1). https://dblp.org/rec/journals/tosem/ZhouXLC14.html **[abstract]**: 6 open-source systems; size does confound OO metric-fault associations.
**Gil, Lalouche**, 2017, *EMSE*. https://doi.org/10.1007/s10664-017-9513-5 **[abstract]**: a metric's "validity" can be predicted from its correlation with size (R² up to 0.97).
**Tahir et al.**, 2021, *EMSE*. https://arxiv.org/abs/2106.04687 **[read, in part]**: more data; the size effect is not always significant for all metrics. The dispute is open.

**Radjenović, Heričko, Torkar, Živkovič**, 2013, *IST* 55(8):1397-1418, systematic review, 106 studies. https://doi.org/10.1016/j.infsof.2013.02.009 **[read, in part]**
- CBO, WMC, RFC effective; LCOM middling; DIT, NOC untrustworthy; process metrics (change history) beat static code metrics for post-release faults. Few studies adjust for size.

No formal effect-size meta-analysis controlling for size was found. **Verdict:** coupling counts predict where defects are, but mostly because large classes have more of both. The increment over size is small or contested. Cohesion (LCOM) has the weakest record. Nothing here shows that lowering coupling lowers defects.

## 5. Martin's package metrics

**Martin**, 1994 onward; *Agile Software Development* (2002). **[memory]**
- Afferent/efferent coupling, instability I = Ce/(Ca+Ce), abstractness A, distance D = |A+I-1|; acyclic and stable dependencies principles. Argued from design experience; no validation by the author known.

**Hansen, Jónasson, Neukirchen**, 2009, EASA. https://helmut.hi.is/publications/hansen_jonasson_neukirchen_easa2009.pdf **[read]**
- 1,141 SourceForge Java projects (282 mature). Average normalized distance relates significantly to open-defect ratio, but U-shaped: minimum near 0.27-0.33, and projects close to 0 (Martin's ideal) had *more* open defects.
- The outcome is the ratio of open defects to all defects. A journal version exists: JSS 84(7), 2011.
- Objections: open-defect ratio is a weak quality proxy; many projects make tiny effects significant; authors say per-project prediction is not possible.

**Elish, Al-Yafei, Al-Mulhem**, 2011, *Advances in Engineering Software* 42(10). https://doi.org/10.1016/j.advengsoft.2011.06.001 **[abstract]**
- Eclipse only: package fault models from Martin metrics beat MOOD and CK suites. Size control not checked.

**Petrić, Hall, Bowes**, 2020, QUATIC. https://doi.org/10.1007/978-3-030-58793-2_11 **[abstract]**
- Four open-source systems: A, I, D have an inconsistent relation with defect-proneness; strong in some projects, absent in others.

**Hyrynsalmi et al.**, 2009 https://utupub.fi/handle/10024/165089 ; **Almugrin, Albattah, Melton**, 2016 (indirect-coupling variants, 7 systems, correlated with maintenance and testing effort) **[abstract]**.

**Verdict:** little evidence, contradictory in direction. No validation of the stable dependencies principle with an outcome was found (searched: "Martin metrics validation defects", "stable dependencies principle empirical"; a Waterloo thesis by Champaign on packaging stability was located, its conclusions not checked).

## 6. Cycles and dependency-graph position

**Zimmermann, Nagappan**, 2006, MSR-TR-2006-126. https://www.microsoft.com/en-us/research/wp-content/uploads/2016/02/tr-2006-126.pdf **[read]**
- Windows Server 2003, 2,252 binaries, 28.3 MLOC: binaries in dependency cycles had on average twice as many failures; failures rise with clique size. One proprietary system; that comparison is not size-adjusted.

**Zimmermann, Nagappan**, 2008, ICSE. https://doi.org/10.1145/1368088.1368161 **[abstract]**
- Same system: network measures gave recall 10 points above complexity metrics and found 60% of developer-identified critical binaries, twice as many.
- **Premraj, Herzig**, 2011, ESEM https://www.st.cs.uni-saarland.de/publications/files/premraj-esem-2011.pdf **[abstract]**: on JRuby, ArgoUML, Eclipse the result holds under random splits, but network metrics give no advantage in forward-release or cross-project prediction.

**Nagappan, Ball**, 2007, ESEM. https://www.microsoft.com/en-us/research/wp-content/uploads/2016/02/tr-2006-03.pdf **[read, in part]**: 2,075 binaries; dependencies plus churn explain post-release failures (R² about 0.63). The dependency share alone is not isolated here.

**Melton, Tempero**, 2007, *EMSE* 12:389-415. https://doi.org/10.1007/s10664-006-9033-1 **[abstract]**: 78 Java applications; about 45% of large enough ones have a cycle of 100+ classes. Prevalence only, no outcome.

**Oyetoyan, Cruzes, Conradi**, 2013, *JSS* 86(12):3162-3182. https://doi.org/10.1016/j.jss.2013.07.039 **[abstract]**: six applications; most defects and defective components sit in cycle-related components. Concentration may reflect size; the adjusted result was not checked.
**Oyetoyan, Falleri, Dietrich, Ježek**, 2015, SANER. https://doi.org/10.1109/SANER.2015.7081834 **[abstract]**: classes near cycles are more change-prone; cycle subtype and package position do not separate harmful from harmless.

**Mo, Cai, Kazman, Xiao, Feng**, *IEEE TSE* 47(5), 2021. https://www.cs.drexel.edu/~yc349/papers/2019/tse2019.pdf **[read, in part]**
- 19 projects: files in anti-patterns have more bugs and changes (Hedges' g 1.2-2.7). The strongest patterns (Unstable Interface, Crossing) use co-change history; package cycles have the smallest impact. Size is addressed only weakly.

**Cai, He, Qian, Kochinski, Zhang, Jaspan, Bianco**, ICSE 2025, \"Understanding Architectural Complexity, Maintenance Burden, and Developer Sentiment\". https://par.nsf.gov/servlets/purl/10590984 **[read]**
- 1,252 C++/Java projects, density metrics, language controlled. Higher propagation cost, file-cycle density and improper-inheritance density go with a smaller share of code spent on features versus bug fixes. **Package cycles, decoupling level, file count and LOC showed no significant relation.** Cross-sectional.

**Cycle evolution.** Falleri, Laval et al. (2011) rank package cycles; no outcome. https://hal.archives-ouvertes.fr/hal-00692569 **[abstract]**. Gnoyke, Schulze, Krüger (*JSS* 2024; 485 releases, 14 systems): class-level cycles tend to grow complex **[abstract]** https://jacobkrueger.github.io/assets/papers/Gnoyke2024ArchitectureSmellEvolution.pdf

**Propagation cost / core files.** Sturtevant, 2013, MIT thesis https://dspace.mit.edu/handle/1721.1/79551 **[abstract]**: one firm, eight versions; architectural complexity accounts for up to 50% lower productivity, 3x defect density, roughly 10x turnover. Single company, unpublished in that form. MacCormack, Baldwin, Rusnak (*Research Policy* 2012) define and compare propagation cost but test organisational mirroring, not outcomes **[read, in part]**.

No before/after or experimental study showing that breaking cycles reduces defects or effort was found.

## 7. Layering and depth

- No study relating dependency depth or number of layers to defects, change cost or delivery time, with size controlled, was found. Searched: "layered architecture dependency depth defects maintainability", "layering violations empirical", "dependency layers software defects".
- Nearby: DIT (inheritance depth, not architectural depth) is judged untrustworthy (Radjenović). A technology-transfer report lists layer violations among defects it found https://arxiv.org/pdf/1611.07560 **[abstract]**: anecdotal. Sarkar et al. and others define layering-violation metrics without outcome validation **[memory]**; see also https://arxiv.org/pdf/2106.03079 **[abstract]**.

## 8. What this means for an import-graph score

- Best supported: transitive coupling (propagation cost) and file-level cycle density, both as associations with bug-fix share, defects or change.
- Weak or absent: Martin's main sequence, package-level cycles, layering and depth.
- Every association needs a size control; several headline results do not have one.
