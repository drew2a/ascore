# Sixteen papers, batch 2

Read in full: 9. Not reached: 7.

## Papers

### 1. Zhan 2025 (read: abstract)
Zhan, Mo, Jiang, Wang. IEEE TSE 51(8), 2025. 10.1109/TSE.2025.3587849. Claim: commit-level metrics predict architectural change. Evidence (abstract): 30 projects; 27% of commits changed architecture. Input: source, commits. Size: not stated. MULTI, B by abstract; C would apply if it ties nothing to an outcome, which the text must settle. Tried: IEEE Xplore (abstract, first paragraph, then sign-in), OpenAlex (closed), Semantic Scholar, web search (only a ResearchGate request).

### 2. Jolak 2025 (read: full, preprint)
Jolak, Karlsson, Dobslaw. JSS 225, 2025. 10.1016/j.jss.2025.112382. Claim: architectural smells do not reliably go with worse modularity. Evidence: 8 Java projects, 378 versions, 7 Designite smells against propagation cost, decoupling level, line coverage (Spearman). Mostly no negative link with modularity; size correlated more strongly than smells with coverage. Input: source, builds. Size compared, not controlled. CASE, C (no size control). Route: browser, [SSRN preprint](https://papers.ssrn.com/sol3/papers.cfm?abstract_id=4861145) (June 2024, not the reviewed text).

### 3. Cui 2020 (read: full)
Cui, Guo, Liu, Zheng. Internetware 2020. 10.1145/3457913.3457924. Claim: half of commits change architecture (a new dependency relation across files). Evidence: 16 Apache Java projects, 368,847 commits; 53.4% architectural; bug fixes are 55% of those; Kendall tau 0.47 with lines changed and with files; detector precision 71%, recall 79% on 400 commits. Input: diffs, syntax trees, Jira. Size: reported as a correlate; no outcome. MULTI, C (only describes code). Route: browser, ACM full text.

### 4. Roveda 2018, debt index (read: full)
Roveda, Arcelli Fontana, Pigazzini, Zanoni. SEAA 2018. 10.1109/SEAA.2018.00073. Claim: an index from smells, their severity and history. Evidence: 109 Qualitas projects; 10 followed over 100+ versions. No correlation with SonarQube's debt index; with bugs, Kendall tau significant in 2 of 10 (Ant 0.764, PicoContainer 0.772). Input: compiled source, history. Size not controlled. MULTI, C (no size control; authors' own tool; no validated outcome). Route: browser, [repository PDF](https://boa.unimib.it/bitstream/10281/215588/1/08498240.pdf).

### 5. Navas-Sú 2022 (read: abstract)
Navas-Sú, González-Torres. CONISOFT 2022. 10.1109/CONISOFT55708.2022.00029. Claim: a suite of indirect-coupling metrics grounded in measurement theory. Evidence: none visible. Input: source. Size: not stated. ARG, C. Tried: IEEE Xplore (abstract only), OpenAlex and Semantic Scholar (closed), web search and the university's Orion record (metadata; only the 2023 versions have PDFs).

### 6. Zhou 2009 (read: abstract)
Zhou, Leung, Xu. IEEE TSE 35(5), 2009. 10.1109/TSE.2009.32. Claim: class size confounds the link between object-oriented metrics and change-proneness. Evidence (abstract): Eclipse, three size measures; for many metrics size accounts for the whole association or reverses it. Input: source, history. Size is the subject. CASE, C (one system). Tried: IEEE Xplore (abstract, first paragraphs, then sign-in), web search, OpenAlex, Semantic Scholar.

### 7. Gil 2017 (read: abstract)
Gil, Lalouche. Empirical Software Engineering 22, 2017. 10.1007/s10664-017-9513-5. Claim: a metric's apparent validity follows from its correlation with size. Evidence (abstract): 26 metrics; R-squared up to 0.97; controlling size tends to remove predictive power. Input: source. Size is the subject. MULTI by the abstract, which does not give the number of systems. Tried: Springer (abstract and references only), web search, OpenAlex, Semantic Scholar.

### 8. Almugrin 2016 (read: abstract)
Almugrin, Albattah, Melton. JSS 121, 2016. 10.1016/j.jss.2016.02.024. Claim: indirect-coupling extensions of Martin's metrics relate to package maintainability and testability. Numbers: not seen in the text, so none given. Input: source. Size: unknown. CASE (provisional), C. Tried: ScienceDirect (CAPTCHA), OpenAlex and Semantic Scholar (closed), web search (summaries only).

### 9. Roveda 2018, thesis (read: full, main chapters)
Roveda. PhD thesis, Milano-Bicocca, 2018. [Repository](https://boa.unimib.it/handle/10281/199005). Claim: smells can be detected, indexed and are independent of code smells. Evidence: Arcan validated on students' and developers' judgement; 102 projects, only 14 pairs in 9 projects correlate above 0.5; refactoring four systems gave mixed index movement. Input: compiled source, history. Size not controlled. MULTI, C (no outcome; authors' own tool). Route: browser, repository PDF; chapters 3.4, 5.3, 6, 7.4, 8, 9 read in part or whole, not all 192 pages.

### 10. Zazworka 2013 (read: full, preprint)
Zazworka, Vetrò, Izurieta, Wong, Cai, Seaman, Shull. Software Quality Journal 22(3). 10.1007/s11219-013-9200-8. Claim: four debt detectors point at different problems. Evidence: Hadoop, 13 releases, 30 indicators; little overlap; modularity violations (from co-change) go most with change-proneness, with dispersed coupling also with defects; 9 of 25 indicators show nothing. Input: source, history, bug links. Size not controlled. CASE, C (one system). Route: browser, [author copy](https://iris.polito.it/handle/11583/2506360).

### 11. Mo 2018 (read: full)
Mo, Cai, Kazman, Feng. ICPC 2018. 10.1145/3196321.3196346. Claim: feature decoupling level shows how well architecture supports feature work. Evidence: 17 Java projects; files of one feature co-change far more than others (Cassandra 11.104 against 0.467; p<0.01 everywhere); correlates with decoupling level r=0.65 (0.91 without PDFBox). Input: history, issues, source. No delivery or defect outcome. Size not controlled. MULTI, C (no outcome; authors' measures). Route: browser, ACM reader.

### 12. Le 2016 (read: full)
Le, Medvidovic. ICSE 2016 companion (doctoral symposium). 10.1145/2889160.2889260. Claim: architecture metrics can forecast problems. Evidence, a pilot: bug counts against package-structure Modularization Quality over versions of 9 systems; Pearson from -0.88 (Ivy, 20 versions) to 0.90 (Hadoop, 70), mostly positive, although higher quality should mean fewer bugs. Input: source, commits, Jira. Size not controlled; no significance given. ARG, C (proposal). Route: browser, ACM reader.

### 13. Fang 2023 (read: abstract)
Fang, Cai, Kazman, Lefever. ICSA-C 2023. 10.1109/ICSA-C57050.2023.00035. Claim: new anti-patterns for distributed systems. Evidence (abstract): preliminary; two systems; two confirmed problems missed by existing approaches. Input: source with several kinds of dependency. Size: not stated. CASE, C (two systems; authors' method). Tried: IEEE Xplore (abstract, then sign-in), web search, OpenAlex, Semantic Scholar, Drexel record page.

### 14. Zhan 2026 (read: abstract)
Zhan, Mo, Wang, Jiang. Automated Software Engineering 33, 2026. 10.1007/s10515-026-00652-7. Claim: hotspots found from history coupling carry much of bug-proneness and last long. Evidence (abstract): ten long-lived projects. Input: history, issues. Size: not stated. MULTI, C (outcome partly inside the measure; authors' method). Tried: Springer (abstract and references), web search, OpenAlex, Semantic Scholar.

### 15. Kouroshfar 2016 (read: full)
Kouroshfar. PhD dissertation, George Mason, 2016. 10.13021/mars/4968. Claim: co-changes across modules go with more defects. Evidence: negative binomial regression with log LOC, seven systems; cross-module effect larger in recovered views, except the high-level package view in OpenJPA and Camel. With random modules in five projects the pattern stayed in HBase and Cassandra and reversed in three. Input: history, recovered modules. Size controlled; effect held. CASE, B. Route: open copy, [GMU repository](https://digitalcollections.gmu.edu/record/76968).

### 16. Lee 2021 (read: full)
Lee, Wong, Li, Chu. IEEE Access 9, 2021. 10.1109/ACCESS.2021.3128438. Claim: shapes of the developer and function-call network differ in fault-proneness. Evidence: gedit, Nagios Core, NGINX, redis; 1,026 releases; 13 substructures, ANOVA significant at 0.05; more developers on the same functions mattered little. Input: call graph, history, bugs. Size not controlled. CASE, C (no size control). Route: browser, IEEE Xplore open access.

## What the note must change

1. "None found. No study links Q or a like measure to defects or effort." (table, Modularity row), and in the short answer "a stand-in, modularity, that nobody has tied to an outcome". Too strong. Le and Medvidovic 2016. Corrected: "No study links Q to defects or effort. One pilot, on nine systems with no control for size, set package Modularization Quality against bug counts and found correlations of both signs (-0.88 to 0.90), so no direction is known." In the short answer: "that no study has shown to go with any outcome".
2. "It held under recovered modules and fine-grained packages, but not under top-level packages in two of the systems, OpenJPA and Camel." Incomplete. Kouroshfar 2016. Add: "In the author's dissertation, with modules drawn at random in five projects, crossing co-changes still went with more defects than inner ones in two, HBase and Cassandra, and with fewer in three."
3. Register, "Cui and others 2020 | Architectural changes in commits | MULTI | B | A". Corrected: "MULTI | C; describes code, no outcome | F". Cui.
4. Register, "Jolak and others 2025 | Smells and maintainability | CASE | C; authors' tool | A". The reason is wrong: the detectors are Designite and DV8, not the authors'. Corrected: "CASE | C; no size control, preprint read | F". Jolak.
5. Register, "Roveda and others 2018 | A debt index | ARG | C | A". Corrected: "MULTI | C; no size control, authors' tool | F". Roveda SEAA.
6. "37 are at B and 91 at C." Follows from item 3: "36 are at B and 92 at C."
7. "20 still rest on an abstract alone". Follows from items 3 to 5: "17". `good-architecture/wanted.md` should drop the three as well.

## Still not reached

| Paper | Link | What stopped each route |
| --- | --- | --- |
| Zhan 2025 | https://doi.org/10.1109/TSE.2025.3587849 | IEEE sign-in; no open copy in OpenAlex, Semantic Scholar, web search |
| Navas-Sú 2022 | https://doi.org/10.1109/conisoft55708.2022.00029 | IEEE abstract only; university record is metadata; no open copy |
| Zhou 2009 | https://doi.org/10.1109/TSE.2009.32 | IEEE sign-in; no open copy |
| Gil 2017 | https://doi.org/10.1007/s10664-017-9513-5 | Springer paywall; no open copy |
| Almugrin 2016 | https://doi.org/10.1016/j.jss.2016.02.024 | ScienceDirect CAPTCHA, not attempted; no open copy |
| Fang 2023 | https://doi.org/10.1109/ICSA-C57050.2023.00035 | IEEE sign-in; no open copy found |
| Zhan 2026 | https://doi.org/10.1007/s10515-026-00652-7 | Springer paywall; no open copy |

The Internet Archive answered every request with 429 and a notice of suspected bot traffic, so that route was dropped. The CORE search returned errors. Gil and Zhou bear directly on the size dispute the note calls open and are the two most worth getting by hand.
