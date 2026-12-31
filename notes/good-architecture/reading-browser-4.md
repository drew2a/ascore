# Seven papers read through the browser, 31 December 2026

Read in full: 3 (Vidal, Melton, Elish). Preview or abstract only: 4.

## Entries

**1. Elish, Al-Yafei, Al-Mulhem.** Advances in Engineering Software 42(10), 2011. https://doi.org/10.1016/j.advengsoft.2011.06.001
Claim: Martin's package metrics predict faults better than the MOOD and CK suites. Evidence: Eclipse 2.0, 2.1, 3.0 (376, 433, 660 packages). Rank correlation of predicted with actual faults: Martin 0.64 to 0.72, MOOD 0.15 to 0.22, CK 0.27 to 0.40. Distance alone correlates 0.09 (pre-release) and 0.12 (post-release); class count 0.49 and 0.45. Input: source, fault data. Size: not controlled; class count is a predictor.
**CASE, C** (one system, no size control). **Read: full**, author's copy on ResearchGate (ScienceDirect shows a preview).
Selection (section 3.2): "stepwise selection", forward and backward, at 95% confidence. Martin-only pre-release models, trained on 2.0 (tested on 2.1) and on 2.0 and 2.1 (tested on 3.0), kept number of classes and efferent coupling (Table 2; section 5 confirms); no pre-release model kept distance. The post-release ones, same releases, kept number of classes, efferent coupling, instability and distance (Table 3; section 5). The copy's text lost table columns, so the metric names rest on the authors' prose.

**2. Ma, Chen, Yang, Zhou, Xu.** Information and Software Technology 69, 2016. https://doi.org/10.1016/j.infsof.2015.09.001
Claim: network measures are of practical value when inspection effort is counted, depending on the setting. Evidence: 11 projects, 39 releases. They improve on code metrics for most projects in cross-validation, outperform them across releases, and are not superior across projects. Effects differ between projects. No effect sizes shown. Input: source, fault data. Size: control not shown.
**MULTI, B** (provisional). **Read: preview**, ScienceDirect: abstract, introduction, section openings, part of the conclusions; no method or results.

**3. Gil, Lalouche.** Empirical Software Engineering 22, 2017, 2585-2611. https://doi.org/10.1007/s10664-017-9513-5
Claim: a metric's validity can be explained by its correlation with size. Evidence: 26 metrics, Chidamber and Kemerer's among them; after transformation, validity is predicted from correlation with size with R-squared up to 0.97; metrics controlled for size tend to lose predictive power. The number of systems is not shown. Input: source; outcome data. Size: the subject.
**MULTI, B** (provisional). **Read: preview**: abstract, notes and references on Springer; ResearchGate shows the first page only.

**4. Zhou, Leung, Xu.** IEEE Transactions on Software Engineering 35(5), 2009, 607-623. https://doi.org/10.1109/TSE.2009.32
Claim: class size confounds the link between object-oriented metrics and change-proneness. Evidence: Eclipse; three size measures; cohesion, coupling and inheritance metrics. The confounding generally inflates the link; for many metrics it accounts for all of it or reverses its direction. Input: source, change history. Size: the subject.
**CASE, C** (one system). **Read: preview**, IEEE Xplore: abstract and the first paragraph of the introduction.

**5. Feng, Mo.** Journal of Software: Evolution and Process 35(1), 2023 (online 2022). https://doi.org/10.1002/smr.2496
Claim: dependency cycles among classes keep changing, and their shapes evolve differently. Evidence (abstract): 18 open-source projects, cycles followed commit by commit; 28.4% of cycles went on changing (merging, breaking, forming, disappearing); recurring ways of breaking star and circle cycles. No outcome is mentioned. Input: source, git history. Size: unknown.
**MULTI, C** (describes code only). **Read: abstract**, Wiley.

**6. Vidal, Oizumi, Garcia, Diaz Pace, Marcos.** Science of Computer Programming, 2019. https://doi.org/10.1016/j.scico.2019.07.003
Claim: ranking groups of code smells by how they grow finds architectural problems. Evidence: four Java systems. The growth criterion's rank correlation with architects' lists: 0.62, 0.77, 0.14 (0.60 after the intended design was redrawn); on the large system 7 of the top 12 were real. Twenty students ranked five groups much like the tool (mean agreement 0.765). Input: source, versions, expert judgement. Size: not controlled.
**CASE, C** (authors own the tool). **Read: full**, publisher's open page.

**7. Melton, Tempero.** Empirical Software Engineering 12(4), 2007, 389-415. https://doi.org/10.1007/s10664-006-9033-1
Claim: large cycles among classes are common. Evidence: 78 Java applications, dependencies between source files read mostly from bytecode. About 45% of those large enough have a cycle of 100 or more; about 10% one of 1,000 or more. Cycles tended to grow over versions (22 applications) and fell after major refactorings. Input: compiled code or source. Size: no outcome measured.
**MULTI, C** (describes code only). **Read: full**, the author's uploaded manuscript on ResearchGate; its wording differs slightly from the journal abstract.

## What the note must change

1. Table "What ascore covers", Main sequence: "On Eclipse, a model using all of Martin's package metrics predicted faults better than two other metric suites (Elish and others 2011, abstract), which says nothing about distance alone." Wrong: the models kept only the metrics a stepwise selection chose (Elish). Corrected: "On Eclipse, models built from a selection of Martin's package metrics, the number of classes among them, predicted faults better than two other suites (Elish and others 2011, full; one system, size not controlled). Distance from the line was in none of the pre-release models, was used in post-release ones, and alone correlated 0.09 and 0.12 with faults, against 0.49 and 0.45 for the number of classes."

2. "Imports as a predictor": "In 11 projects, network measures added almost nothing to code metrics across projects and something within a project (Ma and others 2016, abstract)". Too weak, and it omits the later-release result (Ma). Corrected: "In 11 projects, with inspection effort counted, network measures improved on code metrics for most projects in cross-validation, did better than them on a later release, and were not superior across projects (Ma and others 2016, publisher's preview)." The later-release result disagrees with Premraj and Herzig, cited above it in the note.

3. Register: "Elish and others 2011 | Martin's metrics and defects, Eclipse | CASE | C; one system | A". Corrected: "C; one system, no size control | F" (Elish).

4. Register: "Melton, Tempero 2007 | How common cycles are | MULTI | C; no outcome | A". Corrected: read mark "F" (Melton).

5. "Limits of this note": "Of the 144 rows of the register, 12 still rest on an abstract alone" and "lists the 32 that are still unread". With Elish and Melton read: 10 rows. With Vidal also read: 29 unread. `good-architecture/wanted.md` should drop these three rows. "How the sources were found and graded" should mention this later pass (3 more read in full).

Vidal, Gil, Zhou and Feng force no change: the note cites none of them.

## Still not reached

| Paper | Link | What stopped each route |
| --- | --- | --- |
| Ma and others 2016 | https://doi.org/10.1016/j.infsof.2015.09.001 | ScienceDirect: preview only. Web search and OpenAlex: no open copy; the author's home page lists no copy |
| Gil, Lalouche 2017 | https://doi.org/10.1007/s10664-017-9513-5 | Springer: subscription preview. ResearchGate: first page only, full text on request. Search and OpenAlex: no open copy |
| Zhou, Leung, Xu 2009 | https://doi.org/10.1109/TSE.2009.32 | IEEE Xplore: sign-in after the first paragraph. ResearchGate: request only. The author's page links to IEEE only. OpenAlex: closed |
| Feng, Mo 2022 | https://doi.org/10.1002/smr.2496 | Wiley: abstract only; the full-text address redirects to it. Search and OpenAlex: no open copy |

No CAPTCHA appeared on any page opened in this pass. The Internet Archive answered 429 to the first request for the Melton copy, and no further request was made to it.
