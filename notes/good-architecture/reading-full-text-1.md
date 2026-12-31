# Full-text reading, batch 1

Twenty papers. Eleven read in full, nine not. Level follows the rules of the note: design sets the start, named faults lower it one step.

## Papers

### 1. Bijlsma, Ferreira, Luijten, Visser. Software Quality Journal 20(2), 2012. 10.1007/s11219-011-9140-0
**Claim:** systems the SIG model rates higher resolve issues faster. **Evidence:** 10 open-source projects, 120 snapshots; 89 used for defects, 62 for enhancements. Maintainability against resolution speed: Spearman 0.64 (defects), 0.53 (enhancements). Module coupling 0.55 and 0.69. Volume 0.33 and 0.61. **Input:** source, issue tracker. **Size:** not controlled; volume is reported as its own correlate. Snapshots of one system count as separate points.
MULTI, C (authors sell the model; no size control). Read: full.

### 2. El Emam, Benlarbi, Goel, Rai. IEEE TSE 27, 2001. 10.1109/32.935855
**Claim:** class size confounds object-oriented metrics. **Evidence:** 174 C++ classes of one telecom framework, 192 field faults in 70 classes. WMC, CBO, RFC and NMA predicted faults alone; none did after size. DIT and NPAVG never did. Their reanalysis of another 32-class system found design metrics that survived size. **Input:** source, fault records. **Size:** controlled; the effect vanished.
CASE, C (one system). Read: full (the authors' NRC report ERB-1062).

### 3. Evanco. IEEE TSE 29(7), 2003. 10.1109/TSE.2003.1214331
**Claim:** size is not a confounder in El Emam's sense, because it is not known before many of the metrics. Adding it can produce misspecified models. **Evidence:** argument and examples. **Input:** none. **Size:** the subject of the dispute.
ARG, C. Read: abstract.

### 4. Subramanyam, Krishnan. IEEE TSE 29(4), 2003. 10.1109/TSE.2003.1191795
**Claim:** some CK metrics explain defects beyond size. **Evidence:** one e-commerce suite, 706 classes (405 C++, 301 Java), field and acceptance defects. WMC held in C++, not in Java. Coupling worked through an interaction with inheritance depth: at mean depth, more coupling meant more defects in C++ and fewer in Java. **Input:** source, design documents, defect logs. **Size:** controlled; size stayed significant, some metric effects remained, signs differ by language.
CASE, C (one company). Read: full.

### 5. Zhou, Xu, Leung, Chen. ACM TOSEM 23(1), 2014. 10.1145/2556777
**Claim:** class size in general confounds the link between object-oriented metrics and fault-proneness; removing it by linear regression improves prediction. **Evidence:** open-source systems (Tahir and others 2021 say six). No effect sizes in the abstract. **Input:** source, defect data. **Size:** the subject; confounding found.
CASE, B. Read: abstract.

### 6. Zhou, Leung, Xu. IEEE TSE 35(5), 2009. 10.1109/TSE.2009.32
**Claim:** size also confounds the link between metrics and change-proneness. **Evidence:** Eclipse; three size measures; cohesion, coupling and inheritance metrics. Size generally inflates the link, and for many metrics accounts for all of it or reverses its direction. **Input:** source, history. **Size:** the subject.
CASE, C (one system). Read: abstract.

### 7. Gil, Lalouche. Empirical Software Engineering 22(5), 2017. 10.1007/s10664-017-9513-5
**Claim:** a metric's apparent validity follows from its correlation with size. **Evidence:** a third-party listing of the abstract says validity can be predicted from that correlation, with R-squared up to 0.97. The number of systems was not seen. **Input:** source. **Size:** the subject.
Design not established, C until read. Read: abstract (third-party paraphrase).

### 8. Briand, Wüst, Daly, Porter. Journal of Systems and Software 51, 2000. 10.1016/S0164-1212(99)00102-8
**Claim:** coupling and inheritance measures predict fault-prone classes beyond size; cohesion does not. **Evidence:** eight student systems of one assignment, 113 classes, 234 test faults. Statement count alone: R-squared 0.21. Size-only model 0.14; coupling and inheritance model 0.53; with size added 0.56. **Input:** source, test records. **Size:** compared, not held fixed in the single-metric tests.
CASE, C (students, one setting). Read: full (report ISERN-98-07, version 2).

### 9. Zimmermann, Nagappan. ICSE 2008. 10.1145/1368088.1368161
**Claim:** network measures on dependency graphs predict defects. **Evidence:** Windows Server 2003 binaries. Closeness found 60% of "critical" binaries, complexity metrics 30%. Recall 0.10 higher than code metrics. Rank correlation about 0.50 for either set, about 0.60 together. **Input:** binaries (calls, imports, registry and more), defects. **Size:** line counts sit in the baseline; graph measures still added. Clique and single-measure results are uncontrolled.
CASE, C (one system). Read: full.

### 10. Premraj, Herzig. ESEM 2011. 10.1109/ESEM.2011.30
**Claim:** the 2008 result does not survive realistic setups. **Evidence:** JRuby, ArgoUML, Eclipse, two releases each. With random splits, network metrics beat code metrics (p < .0001). Predicting the next release or another project, the sets were comparable. **Input:** source, defect history. **Size:** code metrics serve as the baseline.
CASE, B. Read: full.

### 11. Tosun, Turhan, Bener. PROMISE 2009. 10.1145/1540438.1540446
**Claim:** network measures matter for large complex systems, not small ones. **Evidence:** three small embedded C systems and two Eclipse releases. Eclipse, average recall, precision, false alarms: code 69, 50, 14; network 70, 59, 21. Small systems average: code 47, 41, 12; network 32, 33, 14. So no clear gain over code metrics anywhere. **Input:** source, defects. **Size:** baseline includes lines of code.
CASE, B. Read: full.

### 12. Oyetoyan, Cruzes, Conradi. Journal of Systems and Software 86(12), 2013. 10.1016/j.jss.2013.07.039
**Claim:** defects concentrate in and around cycles. **Evidence:** six applications (Java and C#). In Camel 90% of defective classes were in cycles. Cyclic groups had more defects and defective components in most tests. **Input:** source, issue tracker. **Size:** partly. Cycle membership correlates with lines of code, often above 0.5. Defects per line were significantly higher in only three of five systems; openPDC classes went the other way.
CASE, B. Read: full (reprint in Oyetoyan's NTNU thesis).

### 13. Oyetoyan, Dietrich, Falleri, Jezek. SANER 2015. 10.1109/SANER.2015.7081834
**Claim:** classes near cycles change more. **Evidence:** 12 Java systems, 389 versions. Classes inside cycles differed significantly in only 2 systems; counting direct dependents too, in 9. Neither inheritance inside a cycle nor its spread across packages separated harmful cycles. The authors: no evidence that classes in cycles are more change-prone. **Input:** bytecode, change history. **Size:** not controlled, stated as future work.
MULTI, C (no size control). Read: full.

### 14. Melton, Tempero. Empirical Software Engineering 12(4), 2007. 10.1007/s10664-006-9033-1
**Claim:** dependency cycles among classes are widespread. **Evidence:** 78 open and closed Java applications; about 45% of those large enough have a cycle of at least 100 classes. **Input:** source. **Size:** no outcome measured.
MULTI, B (none of the listed faults applies). Read: abstract (seen through a search listing).

### 15. Petrić, Hall, Bowes. QUATIC 2020. 10.1007/978-3-030-58793-2_11
**Claim:** Martin's metrics relate to defects inconsistently. **Evidence:** four Apache Java projects. Among components of similar size, defective ones lay farther from the main sequence in three (p at most 0.0056), not in Derby. Defect ratios far from against near the line: Camel 2.5 to 2.8, Hadoop 1.2 to 5.4, Hive 0.4 to 0.99, Derby about 0.3; most p-values there are not significant. **Input:** source, history (SZZ). **Size:** matched within 30% in the first test only. The conclusion text overstates the table.
CASE, B. Read: full.

### 16. Elish, Al-Yafei, Al-Mulhem. Advances in Engineering Software 42(10), 2011. 10.1016/j.advengsoft.2011.06.001
**Claim:** Martin's suite predicts package faults better than the MOOD and CK suites. **Evidence:** Eclipse, pre- and post-release faults, several releases. No numbers seen. The suite includes coupling counts, so this says nothing about distance alone. **Input:** source, defects. **Size:** unknown.
CASE, C (one system). Read: abstract.

### 17. Almugrin, Albattah, Melton. Journal of Systems and Software 121, 2016. 10.1016/j.jss.2016.02.024
**Claim:** Martin's coupling metrics extended to indirect dependencies predict package maintainability and testability. **Evidence:** seven open-source systems (four for maintainability, five for testability); positive correlations, regression models. No numbers seen. **Input:** source. **Size:** unknown. How the two outcomes were measured was not seen.
CASE, B, provisional. Read: abstract (seen through search listings).

### 18. Zhang. ICSM 2009. 10.1109/ICSM.2009.5306304
**Claim:** ranking files by lines of code finds defects well. **Evidence:** Eclipse 2.0, 2.1, 3.0, replicated on NASA data. From the author's slides: in Eclipse 3.0 the largest 20% of files held 62% of pre-release and 61% of post-release defects; rank correlation of size and defects 0.26 to 0.59. **Input:** source, defects. **Size:** is the measure.
CASE, B. Read: abstract, plus the author's slides.

### 19. Sjøberg, Yamashita, Anda, Mockus, Dybå. IEEE TSE 39, 2013. 10.1109/TSE.2012.89
**Claim:** code smells add little to effort once size and changes are known. **Evidence:** six hired developers, four functionally equal Java systems, 298 modified files, timed. None of 12 smells raised effort after adjustment; Refused Bequest lowered it. Adjusted R-squared: smells without size 0.36, file size instead of smells 0.38, size, changes and smells 0.58. **Input:** source, timed work. **Size:** controlled; smell effects disappeared.
CASE, B. Read: full.

### 20. Korson, Vaishnavi. Empirical Studies of Programmers, 1986. https://ifsq.org/work-korson-1986.html
**Claim:** modular programs are faster to modify. **Evidence:** secondary accounts only: four experiments, 16 people, programs of about 900 lines. An external replication of one (Daly and others 1994, 10.1109/ICSM.1994.336790, abstract) got "strikingly different" results. **Input:** experiment. **Size:** same task, two versions.
EXP, C (one small program per task). Read: not even the abstract; secondary only.

## What the note must change

1. Section 2: "The standard gives no measure, and we found no study that tests the five against defects or effort one by one." Too strong. Bijlsma tests analysability, changeability and testability one by one, under the earlier standard (ISO 9126). Corrected: "The standard gives no measure. One study of a vendor's model, on the earlier standard, tied analysability, changeability and testability each to faster issue resolution (Bijlsma and others 2012; 10 projects, size not controlled, correlations 0.44 to 0.68). We found none for modularity or reusability."

2. Section 2: "The authors worked for the company that sells the model." Wrong in part (Bijlsma). Corrected: "Two of the four authors worked for the company that sells the model." Mark it full.

3. Section 3, Cycles: "Oyetoyan and others (2015, SANER, abstract) found that classes near cycles change more, and that the kind of cycle does not tell the harmful from the harmless." Incomplete in the part that matters (Oyetoyan 2015). Corrected: "Oyetoyan and others (2015, SANER, full) studied 12 Java systems. Classes inside cycles changed significantly more in only 2; counting the classes that depend on a cycle, in 9. Size was not controlled. Neither inheritance inside a cycle nor its spread across packages told the harmful cycles from the harmless." In the register: MULTI, C (no size control), F, in place of CASE, B, A.

4. Section 3, Cycles: "Oyetoyan, Cruzes and Conradi (2013, JSS 86(12), abstract) found most defects in components related to cycles in six applications." Incomplete (Oyetoyan 2013). Add: "The cyclic components were also the larger ones; per line of code, defects were significantly higher in three of the five systems tested." In the register, "size not checked" is wrong. Corrected: "CASE, B; size handled only by defects per line, mixed; F".

5. Section 3, Cycles: "Premraj and Herzig (2011, ESEM, abstract) repeated it on three open-source systems and found no advantage when predicting a later release or another project." True but half (Premraj; Tosun). Corrected: "Premraj and Herzig (2011, full) repeated it on three open-source systems: network measures won on random splits and had no advantage on a later release or another project. Tosun and others (2009, full) found no clear gain over code metrics on Eclipse and on three small systems." Add Tosun to the register: CASE, B, F.

6. Section 3, size: "Subramanyam and Krishnan (2003, abstract) found some effect left after size in industrial code". Too simple (Subramanyam). Corrected: "... found some effect left after size in one company's code (706 classes), different in C++ and Java, and for coupling opposite in sign at average inheritance depth (2003, full)."

7. Table "What ascore covers", Main sequence: "In four systems the relation came and went (Petrić and others 2020, abstract)." The finding holds but lacks its strongest part (Petrić). Corrected: "In four Java systems, comparing components of similar size, defective ones lay farther from the line in three; the size of the effect ranged from several times more defects to fewer (Petrić and others 2020, full)." In the register split the row: Petrić CASE, B, F; Elish CASE, C (one system), A.

8. Same cell, add one sentence (Elish, abstract only): "On Eclipse, a model using all of Martin's package metrics predicted faults better than two other metric suites (Elish and others 2011), which says nothing about distance alone."

9. Section 5, add after "None of these compares clearly against size alone." (Sjøberg): "For code smells, a study that timed six developers on four Java systems found that none of 12 smells raised effort once file size and the number of changes were held, and file size alone explained as much as all the smells (Sjøberg and others 2013, full)." Add to the register: CASE, B, F.

10. Section 3, size, add (Briand): "Against this, on eight student systems a model of coupling and inheritance measures fitted faults far better than a model of size measures (R-squared 0.53 against 0.14; Briand and others 2000, full)." Register: CASE, C (students), F.

11. Register row "Korson, Vaishnavi 1986 ... C; secondary source". Incomplete. Add to the row: "an external replication of one of its experiments did not reproduce the result (Daly and others 1994, abstract)."

12. Read marks and counts. El Emam is marked "abstract" in section 3 and F in the register: mark it full in both. Zimmermann 2008 and Bijlsma become full. The counts "25 are at B and 53 at C" and the row total of 81 must be recounted after items 3 to 10.

## Full text not reached

- Evanco 2003: https://doi.org/10.1109/TSE.2003.1214331
- Zhou, Xu, Leung, Chen 2014: https://doi.org/10.1145/2556777
- Zhou, Leung, Xu 2009: https://doi.org/10.1109/TSE.2009.32
- Gil, Lalouche 2017: https://doi.org/10.1007/s10664-017-9513-5
- Melton, Tempero 2007: https://doi.org/10.1007/s10664-006-9033-1
- Elish, Al-Yafei, Al-Mulhem 2011: https://doi.org/10.1016/j.advengsoft.2011.06.001
- Almugrin, Albattah, Melton 2016: https://doi.org/10.1016/j.jss.2016.02.024
- Zhang 2009: https://doi.org/10.1109/ICSM.2009.5306304
- Korson, Vaishnavi 1986: no DOI; https://ifsq.org/work-korson-1986.html
