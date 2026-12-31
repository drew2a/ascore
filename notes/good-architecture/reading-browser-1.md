# Reading of sixteen papers, 31 December 2026

Five were read in full. Eleven were not.

**A route worth reusing.** dl.acm.org is free to read in a real browser. The article page has an online reader (`https://dl.acm.org/doi/epdf/<doi>`) that draws the text in the page. `get_page_text` finds nothing there at first; scrolling the reader and copying the text of its pages into one `<article>` element makes it readable. Other unread papers with ACM DOIs can probably be read the same way.

## Read in full

### Candela, Bavota, Russo, Oliveto 2016
*ACM TOSEM* 25(3), https://doi.org/10.1145/2928268. **Claim:** cohesion and coupling are probably not enough to explain how developers divide classes into packages. **Evidence:** 100 Java libraries from Maven, 2 to 401 KLOC: most are far from an optimal split; against a fair compromise 57% favour cohesion, 9% coupling, 34% are worse on both. 29 developers (11% response): 52% name separation of layers as important, 38% cohesion, 28% low coupling, 21% changing together. **Input:** compiled code, identifiers and comments, survey. **Size:** no outcome. **Grade:** MULTI, C (self-report for motives; the mining part only describes code). **Read: full**, ACM online reader in the browser.

### Zhou, Xu, Leung, Chen 2014
*ACM TOSEM* 23(1), https://doi.org/10.1145/2556777. **Claim:** class size in general confounds the link between object-oriented metrics and fault-proneness. **Evidence:** six open-source systems (Eclipse 2.0, Equinox, JDT core, Lucene, Mylyn, PDE UI; 209 to 3,731 classes), 55 metrics, seven size measures. With size as methods, parameters or lines, it confounds 30% to 95% of metrics, mostly inflating the link, for many accounting for all of it. Removing the effect by regression significantly improves prediction in general. **Input:** source, fault data. **Size:** the subject. **Grade:** CASE, B. **Read: full** (method, results, conclusions), ACM online reader in the browser.

### Tiwari, Rathore 2018
*ISEC '18*, https://doi.org/10.1145/3172871.3172878. **Claim:** coupling and cohesion metrics are much studied; inconsistent definitions and missing context limit their use. **Evidence:** mapping of 137 papers (1991 to 2017) on metrics of object-oriented code, mostly classes, some packages and services; 73% evaluation research; fault prediction is the largest context, 26%. Counts studies, pools no effect, measures no whole-graph property. **Input:** literature. **Size:** not treated. **Grade:** SR, A. **Read: full**, ACM online reader in the browser.

### Garcia, Ivkovic, Medvidovic 2013
*ASE 2013*, https://doi.org/10.1109/ASE.2013.6693106. **Claim:** even the best architecture recovery techniques have low accuracy. **Evidence:** six techniques (nine variants in the results table), eight reference architectures from six systems, 70 KSLOC to 4 MSLOC. Architects verified four (ArchStudio, Bash, Hadoop, OODT); Linux and Mozilla came from earlier researchers. Best mean MoJoFM (100% is a perfect match): ARC 58.76%, ACDC 55.94%. **Input:** source dependencies and text, human ground truth. **Size:** not applicable. **Grade:** CASE, C (ARC is the authors' own technique). **Read: full**, the author's Dropbox copy linked from jgarcia.ics.uci.edu.

### Oliva, Gerosa 2011
*SBES 2011*, https://doi.org/10.1109/SBES.2011.39. **Claim:** structural and co-change dependencies overlap little. **Evidence:** first 150,000 commits of the Apache Subversion repository (2002 to 2005), Java files, 40,518 revisions. Of 270,010 co-change dependencies 91.0% had no direct method call. No minimum support: most pairs changed together once. The converse, 95% of structural dependencies without co-change, is **estimated** from fan-out reference values of 160 other projects, not measured. **Input:** source, history. **Size:** no outcome. **Grade:** MULTI (project count not stated), C (only describes code). **Read: full** (method, results; scanned pages read as images), second author's site, marcoagerosa.com.

## Not read in full

### Evanco 2003
*IEEE TSE* 29(7):670-672, https://doi.org/10.1109/TSE.2003.1214331. **Claim:** size is not a confounder in the causal sense, because it cannot be measured before many of the metrics; adding it to multivariate defect models can misspecify them. **Evidence:** argument with examples (per the abstract). **Grade:** ARG, C. **Read: abstract** (IEEE Xplore in the browser; the text stops at a sign-in).

### Zhang 2009
*ICSM 2009*, https://doi.org/10.1109/ICSM.2009.5306304. **Claim:** lines of code rank modules by defects well and predict defective components reasonably. **Evidence:** Eclipse, replicated on NASA data. The abstract does **not** state the figure of 20% of files holding 60% of defects. **Input:** source, defect data. **Grade:** CASE, B. **Read: abstract** (IEEE Xplore, sign-in; no open copy of the paper found; ResearchGate refused access from this network).

### Ma, Chen, Yang, Zhou, Xu 2016
*Information and Software Technology* 69:50-70, https://doi.org/10.1016/j.infsof.2015.09.001. **Claim:** network measures have practical value for effort-aware fault prediction, depending on setting and project. **Evidence:** 11 open-source systems; within a release, across releases, across projects. No numbers seen. **Input:** source, fault data. **Grade:** MULTI, B. **Read: not read; only a web search summary of the abstract** (ScienceDirect showed a CAPTCHA; no open copy in OpenAlex, Semantic Scholar or search).

### Shin, Bell, Ostrand, Weyuker 2009, and the 2012 journal version
*MSR 2009*, https://doi.org/10.1109/MSR.2009.5069481; *Empirical Software Engineering* 17:390-423, https://doi.org/10.1007/s10664-011-9165-9. **Claim:** call structure helps a model of code attributes, not one that already has history. **Evidence:** 2009, one industrial system: marginal gain over history plus code. 2012, **two** systems, with a data error corrected: **no** gain. **Input:** source, history, faults. **Size:** code attributes include size measures (abstract). **Grade:** CASE, C (industrial, one company assumed, not seen in text). **Read: abstract** of both (IEEE Xplore, Springer; DiVA record diva2:680229 has the open copy but returned 503).

### Elish, Al-Yafei, Al-Mulhem 2011
*Advances in Engineering Software* 42(10):852-859, https://doi.org/10.1016/j.advengsoft.2011.06.001. **Claim:** Martin's package metrics predict faults better than the MOOD and CK package suites. **Evidence:** Eclipse releases, pre-release and post-release faults. No numbers seen. **Input:** source, fault data. **Grade:** CASE, C (one system). **Read: not read; only a web search summary of the abstract** (ScienceDirect route closed by CAPTCHA; the university page showed a bot check; eprints.kfupm.edu.sa search gave no hit).

### Isong, Ekabua 2013
*IJSEKE* 23(10):1513-1540, https://doi.org/10.1142/S0218194013500484. **Claim:** coupling, complexity and size metrics relate strongly to fault-proneness of classes. **Evidence:** systematic review of 29 studies of the CK metrics and lines of code; no pooled numbers in the abstract. **Input:** literature. **Grade:** SR, A. **Read: abstract** (World Scientific page, "No Access"; no open copy of this paper; a 2015 paper by the same authors in another journal is a different text).

### Melton, Tempero 2007
*Empirical Software Engineering* 12:389-415, https://doi.org/10.1007/s10664-006-9033-1. **Claim:** large dependency cycles among classes are common. **Evidence:** 78 Java applications; among those large enough, about 45% have a cycle of 100 or more classes and about 10% one of 1,000 or more. **Input:** source. **Size:** no outcome. **Grade:** MULTI, C (only describes code). **Read: abstract** (Springer preview; the Internet Archive lists a CiteSeerX copy, doi 10.1.1.141.5362, but answered 429 to three fetches).

### Korson, Vaishnavi 1986
*Empirical Studies of Programmers*, pp. 168-186, https://dl.acm.org/doi/10.5555/21842.28893. Title: "An empirical study of the effects of modularity on program modifiability". **Claim** (as IfSQ reports it): programs using information hiding are much easier to modify. **Grade:** EXP, C. **Read: not read; secondary accounts only** (ACM has a record with no abstract and no text; ifsq.org gives a one-line abstract).

### Le, Link, Shahbazian, Medvidovic 2018
*ICSA 2018*, https://doi.org/10.1109/ICSA.2018.00027. **Claim:** architectural smells go with implementation issues and with commits needing more maintenance effort. **Evidence:** 421 versions of 8 open-source systems; authors' own detectors; issue trackers. No effect sizes or size control visible. **Input:** source, issue tracker. **Grade:** CASE, C (authors' tool). **Read: abstract** (IEEE Xplore, sign-in; no open copy found on the author's site or by search; USC server did not answer).

### de Silva, Balasubramaniam 2012
*Journal of Systems and Software* 85(1), https://doi.org/10.1016/j.jss.2011.07.036. **Claim:** no single strategy (minimise, prevent, repair) controls architecture erosion. **Evidence:** a survey of techniques; nothing seen shows a systematic search. **Grade:** ARG, C. **Read: not read; only a web search summary of the abstract** (ScienceDirect route closed by CAPTCHA; St Andrews portal showed a bot check; the repository holds the first author's thesis, not this article).

### Mondal, Schneider, Roy, Roy 2022
*Journal of Systems and Software*, https://doi.org/10.1016/j.jss.2022.111505, preprint https://doi.org/10.2139/ssrn.4021915. **Claim:** automatic detection and classification of architectural change is not yet reliable enough for practice. **Evidence:** a survey; no method, study count or numbers seen. **Grade:** ARG, C until the method is read. **Read: not read; only a web search summary** (SSRN showed a bot check; no arXiv copy; the first author's dissertation at harvest.usask.ca returned 403 and is not archived).

## What the note must change

1. **Candela, meaning bullet "Against, or mixed".** The note: "asked whether developers divide code by cohesion and coupling (29 developers, 100 systems); we have not read the answer." Incomplete. Corrected: "found that the package structure of 100 Java libraries is mostly far from what would optimise cohesion and coupling; of 29 developers of such projects, 52% named separation of layers as a mark of good modularity, 38% cohesion, 28% low coupling and 21% files changing together (Candela and others 2016, *TOSEM*, full; self-report, 11% response)."

2. **Candela, table "What ascore covers", Modularity.** "None found. No study links Q or a like measure to defects or effort." stays true, but the cell lacks the nearest judgement by people. Add: "In 100 Java libraries package structure was mostly far from optimal cohesion and coupling, and most of 29 surveyed developers said other properties guide their packages too (Candela and others 2016, full; self-report)."

3. **Oliva, "What history knows that source does not".** The note: "found some evidence that structural dependencies do not lead to co-change in most cases, and that 91% of co-change links join artefacts with no structural relation." Too strong on the first half and missing its limits. Corrected: "found that of 270,010 co-change pairs of Java files in the first 150,000 commits of the Apache repository, 91% had no direct method call between them, counting pairs that changed together even once (Oliva and Gerosa 2011, full). Their converse, that most structural dependencies produce no co-change, is an estimate from reference values of other projects, not a measurement."

4. **Zhou, "Then comes size".** The note: "Zhou and others (2014, abstract) confirmed the confounding on six open-source systems". Incomplete. Corrected: "Zhou and others (2014, full) confirmed it on six open-source systems, five of them from Eclipse: class size confounded 30% to 95% of 55 metrics, mostly inflating the link and for many accounting for all of it; removing the effect by regression still improved fault prediction."

5. **Shin, "Imports as a predictor".** The note: "in one industrial system call structure added only marginally once history was known (Shin and others 2009, abstract)." Superseded by the authors' journal version. Corrected: "in two industrial systems call structure added nothing once history was known (Shin and others 2012, abstract; the 2009 conference version, on one system, had reported a marginal gain)." Register row "Call structure against history, one industrial system" becomes "two industrial systems, journal version 2012".

6. **Zhang, "Size again".** The note: "Zhang (2009, ICSM, abstract) found that the largest 20% of the files of Eclipse 3.0 held about 60% of its defects." The mark is wrong: the abstract has no such figure. Corrected: "(Zhang 2009, ICSM; figure from the author's slides, paper not read)".

7. **Garcia, "Tests against human judgement".** The note: "compared tools that recover an architecture from source against architectures that the systems' own architects confirmed. Even the best were inaccurate." Too strong on the reference for Garcia. Corrected: "compared recovery techniques with reference architectures, part of them confirmed by the systems' own architects (in Garcia and others, four of eight). Even the best were inaccurate: at most 59% mean agreement in Garcia's study."

8. **Register.**
   - "Garcia, Ivkovic, Medvidovic 2013 | Accuracy of ten recovery techniques | CASE | B | A" is wrong on the count. Corrected: "Accuracy of six recovery techniques | CASE | C; authors' own technique among them | F".
   - "Candela and others 2016 | ... | MULTI | B | A" becomes "MULTI | C; self-report, no outcome | F".
   - "Oliva, Gerosa 2011 | ... | MULTI | B | A" becomes "MULTI | C; no outcome | F".
   - "Zhou and others 2014 | ... | CASE | B | A" becomes read "F".
   - Add the missing row: "Tiwari, Rathore 2018 | Coupling and cohesion metrics, mapping of 137 papers | SR | A; pools no effect | F".
   - "Mondal and others 2022 | ... | SR | A | A": the grade is not supported by anything seen (no systematic search shown), by the standard applied to de Silva. Suggested: "ARG | C | A", to be revisited once read. This one rests on not having read it, not on a reading.

9. **Counts that follow from item 8.** "Of its 136 rows, eight are at level A and none of the eight is about a measure of the whole graph. 37 are at B and 91 at C." Corrected: "Of its 137 rows, eight are at level A ... 34 are at B and 95 at C." (With Mondal left at A: nine and 94.) "Of the 136 rows of the register, 20 still rest on an abstract alone" becomes "Of the 137 rows ..., 16". "`wanted.md` lists the 47 that are still unread" needs the five read papers taken off (42, if no other reading has removed more).

## Still not reached

| Paper | Link | What stopped each route |
| --- | --- | --- |
| Evanco 2003 | https://doi.org/10.1109/TSE.2003.1214331 | IEEE sign-in; no open copy found |
| Zhang 2009 | https://doi.org/10.1109/ICSM.2009.5306304 | IEEE sign-in; only slides open; ResearchGate access restricted |
| Ma and others 2016 | https://doi.org/10.1016/j.infsof.2015.09.001 | ScienceDirect CAPTCHA; no open copy found |
| Shin and others 2009 / 2012 | https://mdh.diva-portal.org/smash/record.jsf?pid=diva2:680229 | IEEE sign-in; Springer paywall; DiVA 503; no archived copy. **Worth retrying**: the journal version is listed as open there |
| Elish and others 2011 | https://doi.org/10.1016/j.advengsoft.2011.06.001 | ScienceDirect CAPTCHA route; bot check at KFUPM |
| Isong, Ekabua 2013 | https://doi.org/10.1142/S0218194013500484 | World Scientific "No Access"; no open copy |
| Melton, Tempero 2007 | https://doi.org/10.1007/s10664-006-9033-1 | Springer paywall; Internet Archive 429. **Worth retrying**: http://web.archive.org/web/20220403194857/https://citeseerx.ist.psu.edu/viewdoc/download?doi=10.1.1.141.5362&rep=rep1&type=pdf (content not checked) |
| Korson, Vaishnavi 1986 | https://dl.acm.org/doi/10.5555/21842.28893 | No full text at ACM; no open copy found |
| Le and others 2018 | https://doi.org/10.1109/ICSA.2018.00027 | IEEE sign-in; no open copy found |
| de Silva, Balasubramaniam 2012 | https://doi.org/10.1016/j.jss.2011.07.036 | ScienceDirect CAPTCHA route; bot check at St Andrews |
| Mondal and others 2022 | https://doi.org/10.2139/ssrn.4021915 | SSRN bot check; no arXiv or archived copy |

No check against automated readers was solved or worked around. The Internet Archive began answering 429 after a handful of address-listing requests from this session, which limited the third route.
