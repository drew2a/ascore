# Third batch: sixteen papers

Read on 31 December 2026. Two were read in full. Fourteen were not. Grades given for
papers read only at the abstract are provisional.

## Papers

**1. Feng, Mo 2022.** Fine-grained analysis of dependency cycles among classes. *J. Software: Evolution and Process* 35(1). https://doi.org/10.1002/smr.2496
Claim: cycles keep changing, and shapes evolve differently. Evidence: commits of 18 open-source projects; 28.4% of cycles kept changing (aggregating, breaking, forming, disappearing). Input: source, history. Size: not seen. Grade: MULTI, C (no outcome). Read: abstract (Wiley page; ResearchGate shows a one-page preview; no open copy found).

**2. Al-Mutawa, Dietrich, Marsland, McCartin 2014.** On the Shape of Circular Dependencies in Java Programs. ASWEC. https://doi.org/10.1109/aswec.2014.15
Claim: most package cycles are local to a branch of the package tree, formed around parent packages. Evidence: the Qualitas Corpus; numbers not seen. Input: compiled code or source. Size: not seen. Grade: MULTI, C (describes code only). Read: abstract (IEEE asks for sign-in; ResearchGate has no file). A thesis by the first author is open at mro.massey.ac.nz; it is a different work and was not read.

**3. Lippert, Roock 2006.** *Refactoring in Large Software Projects.* Wiley. ISBN 978-0-470-85892-9.
Claim, evidence, numbers: none read. Grade: ARG, C. Read: nothing (a web search found only shop and catalogue pages; no free excerpt).

**4. Binkley, Schach 1998.** Validation of the coupling dependency metric as a predictor of run-time failures and maintenance measures. ICSE, 452-455. https://doi.org/10.1109/ICSE.1998.671604
Claim: the coupling dependency metric beats many competing metrics at predicting run-time failures and maintenance measures. Evidence: four case studies (COBOL, C, C++, Java); no effect sizes seen. Input: design or source, failure and maintenance records. Size: not seen. Grade: CASE, B at most. Read: abstract (IEEE page; no open copy found).

**5. Bian, Parande, Koru, Zhao 2016.** Testing the theory of relative dependency from an evolutionary perspective. *J. Software: Evolution and Process* 28(5), 340-371. https://doi.org/10.1002/smr.1774
Claim: smaller modules have more dependencies per line at every product age, more so under continuous refactoring. Evidence: consecutive releases of several products; count and numbers not seen. Input: source across releases. Size: it is the subject. Grade: C (no outcome tied). Read: abstract (Wiley page; no open copy found).

**6. Cataldo, Nambiar 2012.** Geographic distribution, technical coupling and quality. *J. Software: Evolution and Process* 24(2), 153-168. https://doi.org/10.1002/smr.477
Claim: logical dependencies among architectural components matter significantly more than syntactic ones; uneven distribution of developers goes with more defects. Evidence: 189 projects of one organisation; effect sizes not seen. Input: history, dependencies, organisation data. Size: not seen. Grade: MULTI, C (one company). Read: abstract (Wiley page; no open copy found).

**7. Zhang, Cheung, Chen, Zhou, Luo 2019.** File-level socio-technical congruence and bug proneness. *JSS* 156, 21-40. https://doi.org/10.1016/j.jss.2019.05.030
Claim: missing developer links relate to bug proneness more than congruence does. Evidence: five open-source projects; numbers not seen. Input: source, history, developer communication. Size: not seen. Grade: CASE, B at most. Read: abstract (ResearchGate has no file; the HKUST repository asks for a CAPTCHA; no copy on two authors' pages).

**8. Besker, Martini, Bosch 2018.** Managing architectural technical debt. *JSS* 135. https://doi.org/10.1016/j.jss.2017.09.025
Claim: a unified descriptive model of architectural debt, from a systematic review. Input, size: not applicable. Grade: SR, A. Read: abstract (ScienceDirect robot check; the Chalmers record shows no file; the file on ResearchGate under this record is the shorter 2016 conference paper, and only its opening was shown).

**9. Hochstein, Lindvall 2005.** Combating architectural degeneration: a survey. *IST* 47(10), 643-656. https://doi.org/10.1016/j.infsof.2004.11.005
Claim: surveys technologies that identify, treat and research degeneration, with its causes and prevention. No evidence or numbers seen. Grade: ARG, C. Read: abstract, now seen first-hand on ResearchGate (no file there; the Fraunhofer record offered none; no author copy found).

**10. Zhang, Shen, Wan, Wang, Lo, Yang.** A comparative evaluation of architectural smell detection tools for Java systems. *JSS* 246 (2027 issue). https://doi.org/10.1016/j.jss.2026.113193
Nothing is claimed here. Grade: none. Read: title only (OpenAlex and Semantic Scholar hold no abstract; no preprint found; closed access).

**11. Mo, Yin 2020.** Bug-proneness based on evolutionary clique modeling. *IST* 128, 106380. https://doi.org/10.1016/j.infsof.2020.106380
Claim: groups of files coupled in history ("ECliques") hold much of the bug-proneness. Evidence: 33,099 commits of ten open-source projects; a few cliques with few files capture the majority; no effect sizes. Input: history, source. Size: not seen. Grade: MULTI, C (outcome partly inside the measure, since the cliques come from bug-fixing co-change). Read: abstract (Semantic Scholar; no open copy found).

**12. Oizumi, Garcia, Colanzi, Ferreira, von Staa 2014.** When code-anomaly agglomerations represent architectural problems. SBES. https://doi.org/10.1109/SBES.2014.18
Claim: architectural problems show in groups of code anomalies much more often than in single ones. Evidence: 7 systems, 5418 anomalies, 2229 agglomerations. Input: source, people's knowledge of the problems. Size: not seen. Grade: CASE, B at most. Read: abstract (IEEE asks for sign-in; no open copy of this version found).

**13. Vidal, Oizumi, Garcia, Díaz Pace, Marcos 2019.** Ranking architecturally critical agglomerations of code smells. *Science of Computer Programming* 182, 64-85. https://doi.org/10.1016/j.scico.2019.07.003
Claim: one of five ranking criteria helps find places with architectural problems. Evidence: 23 versions of 4 systems; more than 80 locations correctly prioritised. Input: source, history or scenarios. Size: not seen. Grade: CASE, C (authors' tool). Read: abstract (free at the publisher, but ScienceDirect showed a robot check; the CONICET copy is restricted; no archived page could be fetched).

**14. Bochicchio, Sas, Gilardi, Arcelli Fontana 2025.** Architectural smells through a pipeline. *IST* 185, 107783. https://doi.org/10.1016/j.infsof.2025.107783
Claim: file pairs with smells change together more. Evidence: 118 Java and C# projects, 112 testable. Both-smelly beat clean in 78.57% of projects (common-language effect size 0.666), beat one-smelly in 71.43% (0.620). One-smelly against clean: effect 0.436, the opposite direction. Input: source (Arcan), history. Size: stratified by the larger file's quartile; both-smelly still ahead (0.65 to 0.71), rejected in 47% of projects for the smallest files, 76% for the largest. Grade: MULTI, C (an author works at the company behind Arcan). Read: full (university archive, open access, in Chrome).

Two cautions on paper 14. Its abstract and text say the median for one-smelly pairs is higher than for clean pairs, but Table 7 gives effect sizes below 0.5 and negative rank-biserial values for that test, overall and in all four size groups. And co-change is not adjusted for whether the two files import each other, which pairs in a dependency smell often do.

**15. Rao, Chimalakonda 2024.** Towards connecting bugs and architecture. ICSA companion. https://doi.org/10.1109/ICSA-C63560.2024.00025
Claim: proposes a framework that traces bugs to their origins to find those that change the architecture. Evidence: none in the abstract. Input: issue tracker, history. Size: not seen. Grade: ARG, C. Read: abstract (IEEE asks for sign-in; no arXiv or author copy found).

**16. Rodrigues, Marques Neto 2026.** Architectural smells in LLM-generated code. SBQS. https://doi.org/10.5753/sbqs.2026.31143
Claim: multi-turn prompting yields more smells than one prompt. Evidence: 5 models, 5 JavaScript/TypeScript systems, 3 runs; 13 smell instances against 42 (rounded-up averages). On one system with 7 planted smells, correction removed 3 or 4. No statistical test. Input: source; git history for hotspots. Size: not controlled; thresholds are partly size, and multi-turn systems had fewer files. Grade: EXP, C (authors' own tool, no outcome). Read: full (SBC open library, curl).

## What the note must change

1. Section "5. None of the known bad structures". The sentence "Sas and others compare within groups of similar size: the link holds for larger classes and packages and is weak or reversed in small ones. The others do not compare clearly against size." is now incomplete (paper 14). Corrected: "Two studies compare within groups of similar size. Sas and others find that the link holds for larger classes and packages and is weak or reversed in small ones. Bochicchio and others (2025, *IST* 185, full; 118 Java and C# projects, an author from the company behind the detector) find that pairs of files that both have smells change together more than clean pairs in every size group, with a common-language effect size of 0.65 to 0.71, significant in 47% of testable projects for the smallest files and 76% for the largest. Size is that of the larger file of the pair. The others do not compare clearly against size."

2. Register, add a row (paper 14): "| Bochicchio and others 2025 | Smells and co-change, 118 projects | MULTI | C; authors' tool | F |". The sentence "Of its 136 rows, eight are at level A and none of the eight is about a measure of the whole graph. 37 are at B and 91 at C." then reads "137 rows" and "92 at C", and "Of the 136 rows of the register" reads 137.

3. Register, the row "| Rodrigues, Marques Neto 2026 | Smells in code written by language models | EXP | C; authors' tool, no size control | A |" (paper 16): read in full. Corrected: "| ... | EXP | C; authors' tool, no outcome, no size control | F |".

4. Section "Limits of this note". "20 still rest on an abstract alone" becomes 19 because of paper 16. The sentence "`good-architecture/wanted.md` lists the 47 that are still unread." is no longer true: papers 14 and 16 are read. The new count has to include what the other batches read. `reading-full-text-5.md`, item 20, also repeats the abstract's claim that one smelly file is better than none; Table 7 does not support it.

Not forced, because only the abstract was read: paper 6 (189 projects of one organisation) agrees with the note that dependencies found in history tell more than syntactic ones.

## Still not reached

| Paper | Link | What stopped each route |
| --- | --- | --- |
| Feng, Mo 2022 | https://doi.org/10.1002/smr.2496 | Wiley: abstract only. ResearchGate: one-page preview. No open copy in OpenAlex, arXiv or search. |
| Al-Mutawa and others 2014 | https://doi.org/10.1109/aswec.2014.15 | IEEE: sign-in. ResearchGate: no file. No open copy (a related thesis only). |
| Lippert, Roock 2006 | ISBN 978-0-470-85892-9 | A book. Only shops and catalogues; no free excerpt. |
| Binkley, Schach 1998 | https://doi.org/10.1109/ICSE.1998.671604 | IEEE: abstract only. No open copy found. |
| Bian and others 2016 | https://doi.org/10.1002/smr.1774 | Wiley: abstract only. No open copy found. |
| Cataldo, Nambiar 2012 | https://doi.org/10.1002/smr.477 | Wiley: abstract only. No open copy found. |
| Zhang and others 2019 | https://doi.org/10.1016/j.jss.2019.05.030 | HKUST repository: CAPTCHA. ResearchGate: no file. Not found on two authors' pages. |
| Besker and others 2018 | https://doi.org/10.1016/j.jss.2017.09.025 | ScienceDirect: robot check. Chalmers: no file. ResearchGate: conference predecessor, opening only. |
| Hochstein, Lindvall 2005 | https://doi.org/10.1016/j.infsof.2004.11.005 | ResearchGate: no file. Fraunhofer: no file link. No author copy. |
| Zhang and others, JSS 246 | https://doi.org/10.1016/j.jss.2026.113193 | Closed; no abstract, preprint or repository copy found. |
| Mo, Yin 2020 | https://doi.org/10.1016/j.infsof.2020.106380 | Closed; search found abstracts only. |
| Oizumi and others 2014 | https://doi.org/10.1109/SBES.2014.18 | IEEE: sign-in. Author page and search: no copy. |
| Vidal and others 2019 | https://doi.org/10.1016/j.scico.2019.07.003 | ScienceDirect: robot check, though the article is free. CONICET: restricted. Wayback: rate limit. |
| Rao, Chimalakonda 2024 | https://doi.org/10.1109/ICSA-C63560.2024.00025 | IEEE: sign-in. No arXiv or author copy. |

Notes on the routes. ScienceDirect showed a robot check on each of the three articles
opened (papers 8, 13, 14), so the links of the other Elsevier papers were not opened.
A person can open paper 13 by hand: it is free to read. The Internet Archive began
answering "429 Too Many Requests" as suspected bot traffic during the batch, and was
not used again after that.

One side effect: while trying to fetch paper 14, a download may have been started in
Chrome under the name `paper-boch-2025.pdf`. Listing `~/Downloads` hung and was
stopped, so it is not known whether the file is there.
