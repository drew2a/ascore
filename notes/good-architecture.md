# What good architecture means, and what of it a tool can measure

Written on 31 December 2026 for issue 103. This is reading, not a change to
ascore. No weight and no formula moves because of this note.

## The short answer

The sources that issue 103 names use the word good in at least seven ways.
The seven are our sorting of those sources, not a finding, and another reader
could draw the lines elsewhere. A tool that reads source can measure three of
them, and git history adds to those three the coupling that leaves no import.
Of the other four, one is a vocabulary with no measure, and three need facts
that are in people's heads or records: what the system is for, where its
boundaries were meant to be, and who works on what.

The three that source can show are these: a change does not spread, the code
has none of the structures known to cause trouble, and parts can be worked on
apart. ascore measures the first two at the level of files. For the third it
has a stand-in, modularity, that no study has shown to go with any outcome. One
part of the score, dead code, belongs to none of the seven.

The evidence is thinner than the confidence with which these ideas are taught.
Almost every link between a structural measure and an outcome is a correlation.
One small before-and-after experiment on two Java systems removed class cycles
and saw run time and memory fall; none that we found shows the same for defects
or cost of change. For the metrics of classes much of the link is the size of
the class, and that dispute is open. For coupling between files one study held
after size was controlled. Several results were never tested against size at
all. We found no controlled study showing that lowering a measure lowers
defects or cost.

Graded by the design of the study, nothing that ascore measures rests on more
than a few observational studies. No review we found pools the effect of a
measure of the whole graph. The reviews that link structure to faults are about
the metrics of classes. One of them finds that change history seems to do
better than static measures after release, and a study of 700 projects finds
the same, though its lead vanished when the effort to inspect the code was
counted.

One gap in the literature is the one ascore's calibration already works in.
The nearest study we found, by Paixão and others, took seven Java systems and
two measures, on changes chosen because those measures moved a lot, and 40%
of the changes meant as refactoring made one of the two worse. We found none
that takes clean-ups not chosen by the measure, in several languages, and
tests several measures of the graph.

## How the sources were found and graded

The method is borrowed from a book project of the same author, where every
claim has an address in a paper and a paper may carry only as strong a claim
as its design allows.

**Finding.** Two searches by keyword came first, on the topics the issue
names. Keywords find only what is called what one thought to ask for. So a
third search walked the citation graph in OpenAlex around 46 of the sources
already found: what they cite, and what cites them. A work was ranked by the
number of our sources that lead to it. 352 works had four or more such paths.
The 156 with five or more were screened by title, and 42 that bear on the
question were read, in two batches. A third pass took the sources that had
been checked at the abstract only and the works from the walk that bear on the
question but had not been opened, 111 in all, and tried to read each in full.
It read 64 in full. The full text of the other 47 was not reached. A fourth
pass tried the 48 papers still unread, those 47 and one not tried before,
through the owner's browser, open copies and the Internet Archive; it read 16
in full and did not reach 32. The browser reached the publishers that show an
article as a web page to any reader, and the paid journals showed what they
show everyone. The Internet Archive refused the requests as too many, and a
search of arXiv by title found none of the papers. The owner then opened seven
of the 32 by hand in the same browser. Three more were read in full, two of
them from copies their authors had posted, and 29 are still not reached. The
walk found seven studies that change this note. The best evidence there is for
cycles was among them, and no keyword had found it.

**Reading.** Each source carries a mark of how far it was checked.

- **full**: the paper or report was fetched and the passages that carry the
  claim and its numbers were checked.
- **abstract**: the claim was checked against the abstract, the publisher's
  record or a summary by a third party. Numbers may be incomplete.
- **memory**: the source is well known and was not fetched. Treat what is
  said of it as a pointer.

**Grading.** Two axes, kept apart. The design says what the study is. The
level says how strongly a claim may rest on it.

| Design | What it is | Level it starts at |
| --- | --- | --- |
| SR | A systematic review or mapping of many studies | A |
| EXP | A controlled experiment, or a deliberate change measured before and after | B |
| MULTI | An observational study of ten or more systems | B |
| CASE | An observational study of fewer than ten systems | B |
| ARG | An argument, a catalogue, a book, a standard, a tool, a survey of opinion | C |

A study drops one level, and the reason is written beside it, when it has no
control for size where it links a measure to an outcome, when it rests on one
system or one company, when its authors own or sell the tool that is
measured, when the outcome is partly inside the measure, when it rests on
what people report of themselves, or when it only describes code and ties
nothing to an outcome or to a judgement by people. No study rises above the level its design
starts at. A source read at the abstract only cannot carry a strong claim
whatever its level.

| Level | How a claim built on it may be worded |
| --- | --- |
| A | "It is shown that" |
| B | The claim names the study and the systems |
| C | An illustration or a pointer, never evidence |

The register at the end of this note gives the design and level of every
source. Of its 144 rows, eight are at level A and none of the eight is about a
measure of the whole graph. 34 are at B and 102 at C.

## Seven meanings of "good"

The list was made by sorting the sources the issue names by what each takes
as the test of a good architecture. The meanings overlap, and 3, 4 and 5 are
three views of one structure.

| # | Meaning | Where it comes from | What a tool needs to see it |
| --- | --- | --- | --- |
| 1 | It fits what the system is for | SEI: quality attribute scenarios, ATAM | The requirements. People hold them. |
| 2 | It has a list of desirable properties | ISO/IEC 25010 | Nothing: the standard names properties and gives no way to measure them. |
| 3 | A change does not spread | Coupling and cohesion, propagation cost, cycles, the core of a system | Source. |
| 4 | Parts can be built, changed and replaced apart | Parnas, design rules, "loosely coupled" in the DORA reports | Source for the structure. People or history for whether the parts are in fact worked on apart. |
| 5 | It has none of the known bad structures | Architectural smells, anti-patterns | Source for some. Source and history for the ones with the strongest evidence. |
| 6 | The code matches the intended design | Erosion and drift, reflexion models | Source and the intent, written down by a person. |
| 7 | The structure matches the organisation | Conway, mirroring, socio-technical congruence | History, the issue tracker, and who reports to whom. |

### 1. Fit to purpose

The SEI's method for evaluating architectures says its purpose is "to assess
the consequences of architectural decisions in light of quality attribute
requirements" (Kazman, Klein, Clements 2000, CMU/SEI-2000-TR-004, full).
Under this view no architecture is good in itself. It is good for a stated
need: this response time, this change made in this many days. Bass, Clements
and Kazman say the same in *Software Architecture in Practice* (memory).

What evidence there is describes what such evaluations find, not whether
they help. Bass, Nord, Wood and Zubrow (2006, CMU/SEI-2006-TR-012, full) read
18 evaluation reports and sorted 99 risk themes. We found no controlled study
of the method's effect on defects or cost of change.

A tool cannot measure this. It matters for how ascore speaks: a number read
from source cannot say an architecture is good for its purpose, and should not
claim to.

### 2. A list of properties

ISO/IEC 25010 (2011, revised 2023, abstract) puts five properties under
maintainability: modularity, reusability, analysability, modifiability and
testability. It is a vocabulary. The standard gives no measure. One study of a
vendor's model, on the earlier standard, tied analysability, changeability and
testability each to faster issue resolution (Bijlsma and others 2012; 10
projects, size not controlled, correlations 0.44 to 0.68). We found none for
modularity or reusability.

The nearest test is of a commercial model built on the earlier standard.
Bijlsma, Ferreira, Luijten and Visser (2012, *Software Quality Journal* 20(2),
full) report that systems the model rates as more maintainable resolve issues
faster. Two of the four authors worked for the company that sells the model.

### 3. A change does not spread

This is the oldest measurable idea and the one with the most data.

**Coupling and cohesion of classes.** Stevens, Myers and Constantine (1974,
memory) argued that low coupling and high cohesion make programs cheaper to
build and change. Chidamber and Kemerer (1994, memory) turned the idea into
six class metrics. A systematic review of 106 studies (Radjenović, Heričko,
Torkar, Živkovič 2013, *Information and Software Technology* 55(8), full in
part) finds that coupling between objects, response for a class and weighted
methods per class do predict which classes have faults, that lack of cohesion
does so poorly, and that the depth and width of inheritance cannot be
trusted. It also finds that measures of change history seem to do better
than static measures for faults after release.

Then comes size. El Emam, Benlarbi, Goel and Rai (2001, *IEEE TSE* 27(7), full)
took one C++ framework of 174 classes and found that the links between these
metrics and faults vanish once class size is controlled. Evanco (2003) disputed
the method, and Subramanyam and Krishnan (2003, full) found some effect left
after size in one company's code (706 classes), different in C++ and Java, and
for coupling opposite in sign at average inheritance depth. Zhou and others
(2014, full) confirmed the confounding on six open-source systems, five of them
from Eclipse: class size confounded 30% to 95% of 55 metrics, mostly inflating
the link and for many accounting for all of it; removing the effect by
regression still improved fault prediction. Tahir and others (2021,
https://arxiv.org/abs/2106.04687, full in part) found that the confounding does
not hold for every metric. Against the view that size explains the link, on
eight student systems a model of coupling and inheritance measures fitted
faults far better than a model of size measures (R-squared 0.53 against 0.14;
Briand and others 2000, full). The dispute is open. What can be said: a large
class has more coupling and more faults, and the part of the link that is not
size is small or contested.

**Propagation cost.** MacCormack, Rusnak and Baldwin (2006, *Management
Science* 52(7), full, working paper) defined it as the share of the system
that an average file reaches through its dependencies, direct and indirect.
The first Mozilla scored 17.35% against 5.16% for Linux, and Mozilla's
planned redesign brought it to 2.78%. That paper measured structure only. The
link to outcomes came later.

MacCormack and Sturtevant (2016, *Journal of Systems and Software* 120, full)
studied two commercial systems of more than 20,000 files each. In one, the
tightly coupled files were 31% of the files and drew 70% of the work on
defects. In the other, core files were 26% and drew 62%. Coupling stayed
significant after lines of code, complexity and language were controlled.
Sturtevant's thesis (2013, MIT, full) studied one firm over eight versions and
found three times the defect density in the most coupled code, and core files
with 3.4 times the defects of files at the edge.

The largest check is from Google. Cai, He, Qian, Kochinski, Zhang, Jaspan and
Bianco studied 1,252 C++ and Java projects ("Understanding Architectural
Complexity, Maintenance Burden, and Developer Sentiment", ICSE 2025, full,
https://par.nsf.gov/servlets/purl/10590239). Higher propagation cost, more
cycles between files and more faulty inheritance went with a smaller share of
code written for features as against fixes. The cycles counted only when taken
per line of code, not per file. Dividing by lines of code is not by itself a
control for size: the divided value can still correlate with it (Chowdhury and
others 2022, on metrics of methods, full). Faulty inheritance means a parent
that depends on its child, or a client that uses both. Cycles between packages,
file count and lines of code showed no significant relation. The study looks at
one moment, not at change over time.

At the level of whole applications, one firm's applications in the largest
dependency cycle cost more to change, also with lines of code controlled on 60
of them (Lagerström and others 2019, full, cost estimated by their owners), and
in another firm indirect coupling explained maintenance cost better than direct
coupling, without a control for size (MacCormack and others 2017, full).

In 105 Python projects, adding dependencies found by type inference raised mean
propagation cost from 15.52% to 27.23% and made decoupling level track change
history better (Jin and others 2020, full, authors' tools).

**Cycles.** Zimmermann and Nagappan (2006, MSR-TR-2006-126, full) found that
binaries of Windows Server 2003 that sat in dependency cycles had on average
twice the failures, with no adjustment for size. Zimmermann and Nagappan (2008,
ICSE, full) showed on the same system that measures of position in the
dependency graph found 60% of the binaries that developers called critical,
twice what complexity metrics found. Premraj and Herzig (2011, ESEM, full)
repeated it on three open-source systems: network measures won on random splits
and had no advantage on a later release or another project. Tosun and others
(2009, full) found no clear gain over code metrics on Eclipse and on three
small systems. Oyetoyan, Cruzes and Conradi (2013, *JSS* 86(12), full) found
most defects in components related to cycles in six applications. The cyclic
components were also the larger ones; per line of code, defects were
significantly higher in three of the five systems tested. Oyetoyan and others
(2015, SANER, full) studied 12 Java systems. Classes inside cycles changed
significantly more in only 2; counting the classes that depend on a cycle,
in 9. Size was not controlled. Neither inheritance inside a cycle nor its
spread across packages told the harmful cycles from the harmless.

The best study of cycles came from the walk. Sosa, Mihm and Browning (2013,
*Manufacturing and Service Operations Management*, full) took 17 Apache Java
applications over 111 releases, 28,394 observations of classes, and
controlled for size. A class in a cycle had 58.3% more defects, and 79.7%
more in a sample matched on the other variables. One standard deviation of
fan-out went with 35.3% more. Larger cycles, more central ones and ones that
cross modules were worse. Propagation cost, in the same model, had a
negative coefficient.

Lagerström, Baldwin, MacCormack, Sturtevant and Doolan (2017, ESSoS, full)
found in Chromium that almost 70% of the files with a known vulnerability
sat in the largest cycle, which held 44% of the files.

Components seldom leave cycles, although one cycle does not stay the same for
long: in 14 Java projects a cycle had only a 50% chance of lasting beyond 4 to
5 releases, where a cycle that changed much of its membership counted as gone
(Sas, Avgeriou, Fontana 2019, full). Oyetoyan's thesis (2015, NTNU, full in
part) followed four systems across releases, and from one release to the next
only 0% to 0.59% of the components in a cycle left it. In the same four
systems, clean components that stayed in a cycle turned defective more often
than clean ones outside (significantly in three of four, for example 12.5%
against 3.2% in Eclipse), with size not controlled (Oyetoyan, Cruzes, Conradi
2014, full). Oyetoyan could not answer whether leaving helps, for want of
cases. Feng, Liu, Ji, Ma and Liang (2024, *Empirical Software Engineering*,
full) read 587 cases in 38 projects where developers did break a cycle of two
classes. In 40% they did it by removing unused or deprecated code, and in 23%
by moving code to a third class. They measured no outcome.

Tools do not agree on what a cycle is. Lefever, Cai, Cervantes, Kazman and
Fang (2021, ICSE-SEIP, full) ran six tools on 10 projects, and the lists of
worst files barely overlapped, on cycles and even on size.

We found no controlled study showing that breaking cycles reduces defects
or effort. The nearest is one start-up's refactoring, described below, where
cliques fell together with other flaws and the effort to fix a bug fell
after. The cycles cannot be told apart from the rest of that work.

**Imports as a predictor.** Schröter, Zimmermann and Zeller (2006, ISESE,
full) are the only ones we found who predicted failures from imports alone.
On 52 Eclipse plug-ins, what a package imports predicted whether it would
fail after release with precision 0.67 against a base rate of 0.37. The
input was which names are imported, not the shape of the graph, and size was
not controlled. It shows that imports say what kind of work a package does.
It does not show that one structure is better than another.

Gong, Rajbahadur, Hassan and Jiang (2022, *IEEE TSE*, full) asked whether
measures of the dependency graph add to code metrics that include size, on 9
projects and 30 versions. They helped in 5 of 9 ways of predicting defects,
sometimes by little. Ma and others (2016) studied 11 projects and counted the
effort to inspect the code. We saw only the publisher's preview, which gives
the conclusions and not the method or the numbers. It says that network
measures improved on code metrics for most projects in cross-validation, did
better on a later release, and were not superior across projects; the abstract
adds that few of the measures were notably related to faults. Premraj and
Herzig found no gain on a later release, but they did not count effort, so the
two are not like for like. In two industrial systems call structure added
nothing once history was known (Shin and others 2012, abstract; the 2009
conference version, on one system, had reported a marginal gain).

**Size again.** Zhang (2009, ICSM; figure from the author's slides, paper not
read) found that the largest 20% of the files of Eclipse 3.0 held about 60% of
its defects. Schwanke, Xiao and Cai (2013, ICSE, full) ranked the files of one
industrial system against their bugs. File size correlated at 0.58, the count
of changes at 0.66, fan-out at 0.45 and fan-in at 0.09. Size beat both measures
of the graph.

**Layers and depth.** We found no study that relates the depth of
dependencies or the number of layers to defects, cost of change or delivery
time. This agrees with what the journal recorded on 15 December 2026, when
depth lost its weight.

### 4. Parts can be worked on apart

Parnas (1972, *CACM* 15(12), full) said a module should hide one design
decision that is hard or likely to change. His evidence was an argument on
one small example. Baldwin and Clark (2000, memory) gave the idea an economic
form: a module behind a stable interface can be replaced without touching the
rest, and that option has value. We found no test of information hiding on
the change history of a large system. The decisions, and how likely each is
to change, are not in an import graph.

Mo, Cai, Kazman, Xiao and Feng (2016, ICSE, full) built a measure of this from
source alone and called it decoupling level: how much of a system splits into
small modules that do not depend on each other. They measured it on 129
projects. On the 41 of them with usable history it agreed with how separately
files and committers changed, with correlations between −0.61 and −0.77. At
Google it correlated with no measure of activity at all (Cai and others,
above). A study of 23 systems found the package structure a limited and
sometimes misleading view of the architecture, which bears on scoring
modularity over folders (Behnamghader and others 2017, full, authors' own
comparison, no outcome).

The 2017 DORA report names "loosely coupled architectures and teams", taken
together, as the strongest predictor of continuous delivery (State of DevOps
2017, full; the book is Forsgren, Humble, Kim 2018, abstract). The measure is a
set of survey questions: can the team deploy on demand without other teams,
make large design changes without creating work for others, finish work without
coordinating outside the team, and test without an integrated environment
(https://dora.dev/research/2019/questions/, full). No code was measured, and
one person often rated both the architecture and the delivery. A score read
from source does not measure what DORA measured, and should not borrow its
result.

### 5. None of the known bad structures

Garcia, Popescu, Edwards and Medvidovic (2009, memory) began the catalogue of
architectural smells. The tested ones today are cyclic dependency, hub-like
dependency, unstable dependency and the god component.

Fontana, Lenarduzzi, Roveda and Taibi (2019, *JSS* 154, full) showed on about
100 Java projects that cyclic, hub-like and unstable dependencies (and the
combination of them) seldom correlate with the code smells found (15 of 19
occurred). The god component was not tested, and no outcome was measured. Sas,
Avgeriou, Pigazzini and Fontana (2022, full) found on 31 Java systems that
classes and packages with smells changed more often in 82% of four-month
periods. After a smell appeared, change became more frequent in 16 systems and
less frequent in 12. Le, Karthik, Laser and Medvidovic (2021, ICSA,
https://arxiv.org/abs/2102.09835, full) predicted which parts would draw issues
and changes from 11 smells over 466 versions of 10 systems. Two studies compare
within groups of similar size. Sas and others find that the link holds for
larger classes and packages and is weak or reversed in small ones. Bochicchio
and others (2025, *IST* 185, full; 118 Java and C# projects, an author from the
company behind the detector) find that pairs of files that both have smells
change together more than clean pairs in every size group, with a
common-language effect size of 0.65 to 0.71, significant in 47% of testable
projects for the smallest files and 76% for the largest. Size is that of the
larger file of the pair. The others do not compare clearly against size.

For code smells, a study that timed six developers on four Java systems found
that none of 12 smells raised effort once file size and the number of changes
were held, and file size alone explained as much as all the smells (Sjøberg and
others 2013, full).

In a study of 21 Apache projects, the number of files flagged by smell
detectors that read the source grew with project size; in the example project
shown, five existing tools had a precision of 5% to 19% for later bug-prone
files, against 44% for the authors' history-based method (Feng and others 2019,
full).

The strongest result is from Mo, Cai, Kazman, Xiao and Feng (2021, *IEEE TSE*
47(5), full in part). They defined six anti-patterns and measured 19
projects. Files caught in them had more bugs and more changes, and more so
with each further pattern. The two patterns that did most are found from
co-change history, not from source alone, and so they partly contain the
outcome they predict. Cycles between packages did least.

Liu, Lefever, Han and Cai (2024, full) counted such patterns in 1,717 Java,
C/C++ and Python projects with the authors' own tool and found them nearly
everywhere. Files in file-level cycles were a median 6.31% of files and drew
7.98% of a year's churn. Files in co-change violations, which are found from
history, were 10.30% and drew 68.27%. Size was not controlled.

### 6. The code matches the intended design

Perry and Wolf (1992, full) named two ways an architecture decays. Erosion is
breaking its rules. Drift is ceasing to notice them. Both are defined against
an intent. Murphy, Notkin and Sullivan (1995, full) made this checkable: an
engineer states the model and maps the source to it, and the tool reports where
the code agrees, diverges or is absent.

Li, Liang, Soliman and Avgeriou (2021, ICPC, https://arxiv.org/abs/2103.11392,
full) asked practitioners. They see erosion both as broken structure and as
its effect on maintenance, they name causes that are mostly not technical,
and they usually notice it by symptoms.

Li, Liang and Avgeriou (2023, *Information and Software Technology*, full)
found the intent where it is spoken: in code review. Of 21,583 review comments
in four OpenStack and Qt projects, 606 named a violation of the architecture,
and about 90% of those were then fixed. An earlier study by the same group of
two OpenStack projects (Li, Soliman, Liang, Avgeriou 2022, ICSA, full) found
cyclic dependency in 11.9% of such threads. Baabad, Zulzalil, Hassan and
Baharom (2022, *IEEE Access*, full) mapped 43 papers and nearly 100 metrics of
erosion. Coupling by dependency is the largest group, 24%. The mapping counts
whether a metric was validated, not how well. A count of rule violations may
mostly follow size: in five Clojure services of one company it rose with lines
of code, Spearman above 0.91 over time (Silva 2025, full), so a boundaries
measure should be a share and not a count.

Without the intent a tool sees stand-ins: cycles, a growing core, smells, and
the trend of these across releases. It can guess an intent from the folder
layout, and then the guess is the tool's. For code smells found by metrics, one
study of five systems had architects confirm the problems: over half of the
detected smells were unrelated to them, and about 41% of the smells tied to
violations were detected (Macia and others 2012, AOSD, full, no size control).
We found no such study for cycles or other measures of the graph.

### 7. The structure matches the organisation

Conway (1968, abstract) said designs copy the communication structure of the
organisation that makes them. MacCormack, Baldwin and Rusnak (2012, *Research
Policy* 41(8), full, working paper) compared matched pairs of products and
found the more loosely organised makers had the more modular product in every
pair. A review of 142 studies found mirroring common in firms and industries
(70% of descriptive studies support it strongly) but not in open collaborative
projects, mostly software, where 56% of descriptive studies do not (Colfer and
Baldwin 2016, full). Nagappan, Murphy and Basili (2008, ICSE, full) predicted
failure-prone binaries in Windows Vista from organisational measures with 86.2%
precision and 84.0% recall, better than churn, complexity, coverage or
dependencies. Cataldo and others (2006, CSCW, full) found on one project that
work finished sooner when the people who needed to coordinate did.

This side needs the history, the tracker and the organisation chart.

## What history knows that source does not

Files that change together are coupled whether or not one imports the other.
Gall, Hajek and Jazayeri (1998, full) showed it on one telecom system.

Cataldo, Mockus, Roberts and Herbsleb (2009, *IEEE TSE* 35(6), full) put the
two kinds of dependency side by side on two industrial projects. A unit rise in
the logarithm of co-change dependencies multiplied the odds of failure by 2.27
in both. Dependencies read from source were weak or dropped out once the others
entered the model. D'Ambros, Lanza and Robbes (2009, WCRE, full) found on three
systems that co-change correlates with defects more than class metrics do, and
less than the plain number of changes. Of 270,010 co-change pairs of Java files
in the first 150,000 commits of the Apache repository, 91% had no direct method
call between them, counting pairs that changed together even once (Oliva and
Gerosa 2011, full). Their converse, that most structural dependencies produce
no co-change, is an estimate from reference values of other projects, not a
measurement.

Kouroshfar, Mirakhorli, Bagheri, Xiao, Malek and Cai (2015, MSR, full) joined
the two. On six systems, co-changes that cross the border between modules went
with more defects than co-changes inside one module, and the effect held with
lines of code controlled. It held under recovered modules and fine-grained
packages, but not under top-level packages in two of the systems, OpenJPA and
Camel. It is a study of co-change that controls for size, and it needs both
the modules and the history. In the first author's
dissertation, with modules drawn at random in five projects, crossing
co-changes still went with more defects than inner ones in two, HBase and
Cassandra, and with fewer in three (Kouroshfar 2016, full).

There is a counter-result. Amaral and others (2020, ICSME, full) measured 29
Apache projects and found a negligible to small correlation between co-change
and the share of a component's commits that were bug fixes, which they call
defect density. Size was not controlled, and the most co-changed components
were removed before the analysis. Dividing by the number of commits takes out
the volume of change, which may be why the link is weaker than in earlier
studies (our reading).

In 15 years of one telephone switch, changing together with many other modules
added nothing to a module's fault potential once its own change history was
known (Eick and others 2001, full).

This is the plainest challenge to scoring an import graph alone. Where the two
were compared, history did better, though in 700 projects the lead vanished
when effort to inspect the code was counted (Majumder and others 2022, full).
That study compares metrics of files, not co-change with imports. On Windows
Vista and Eclipse, a network joining dependencies with who changed what did as
well as or better than either alone (Bird and others 2009, full, no size
control).

## Tests against human judgement and known refactorings

These matter most to ascore, because this is how ascore checks itself.

In favour of whole-graph measures:

- Mozilla's redesign cut propagation cost from 17.35% to 2.78% (MacCormack
  and others 2006). One case.
- Decoupling level moved at known large refactorings and stayed level
  otherwise (Mo and others 2016). The cases were chosen by the authors of
  the measure.
- Bouwers and others (2011, WICSA, full) compared one measure, the evenness
  of the number and size of top-level components, with experts' ratings of
  how easy a system is to analyse. Spearman correlation 0.80 on 14 points.
  The raters and the authors were from one firm.

Against, or mixed:

- Nayebi, Cai, Kazman and others (2019, ICSE-SEIP,
  https://arxiv.org/abs/1811.12904, full) followed one start-up through
  three months of refactoring that its developers judged worth it.
  Propagation cost stayed at 6%. Decoupling level went from 86% to 83%.
  Counts of specific structures fell hard: crossings from 29 to 6, cliques
  from 17 to 10. Lines changed per bug went from 102 to 34 and the time to
  fix a bug fell 30%. The averages over the whole system missed a change
  that the counts caught.
- Pantiuchina, Lanza and Bavota (2018, ICSME, full) took 1,282 commits whose
  authors said they improved cohesion, coupling, readability or complexity.
  The class metrics for those properties mostly did not move.
- Bavota and others (2015, *JSS* 107, full) found on three Java projects that
  more often than not quality metrics show no clear relation to where
  refactoring happens; lines of code was one of the better signals. 42% of
  refactorings touched code with a smell and 7% removed the smell.
- Candela, Bavota, Russo and Oliveto (2016, *TOSEM*, full) found that the
  package structure of 100 Java libraries is mostly far from what would
  optimise cohesion and coupling. Of 29 developers of such projects, 52% named
  separation of layers as a mark of good modularity, 38% cohesion, 28% low
  coupling and 21% files changing together (self-report, 11% response).
- Garcia, Ivkovic and Medvidovic (2013, ASE, full) and Lutellier and others
  (2015, ICSE, full) compared techniques that recover an architecture from
  source with reference architectures, part of them confirmed by the systems'
  own architects (in Garcia and others, four of eight). Even the best were
  inaccurate: at most 59% mean agreement in Garcia's study.

- Paixão, Krinke, Han, Ragkhitwetsagul and Harman (2021, *IEEE TSE* 47,
  full) are the nearest to what ascore does. Seven open-source Java systems,
  18,400 code reviews. They computed the cohesion and coupling of packages
  from the dependency graph before and after each change, kept the 731
  changes that moved those values most, and labelled the intent by hand. Of
  the changes meant as refactoring, 40% made cohesion or coupling worse.
  Developers spoke of structure in 31% of those reviews.
- Stroggylos and Spinellis (2007, WoSQ, full) found class metrics worse on
  average after refactoring commits in two of three Java libraries, with the
  third not agreeing; a comparison of two Apache httpd releases was mixed.
- On three Java systems, developers' ratings of how coupled two classes are
  agreed better with shared vocabulary than with calls between them (Bavota and
  others 2013, full).

Four of the studies against are at the level of classes, not of the system.

Two readings of Paixão's 40% are possible and the study cannot choose
between them: the developers were wrong about their changes, or cohesion and
coupling of packages do not measure what the developers improved. ascore's
own modularity part is a measure of that family.

## What maintainers say

We read the title and body of 134 pull requests from the register in
`notes/calibration`, from 129 repositories in TypeScript, Python, Rust and
Go, and sorted the motives each one states. One pull request can state
several.

Three cautions come first. The sets were chosen by title, and the lists of
cycle removals are the largest, so cycles lead the count. Many of the bodies
were written by coding agents and say so. And one person sorted them, with no
second reader.

| What the pull request names | Pull requests | Can an import graph see it? |
| --- | --- | --- |
| A cycle removed, with no consequence stated | 63 | Yes |
| Layers: who may import whom, which module owns a thing | 18 | In part. The edges are there. The allowed direction is not. |
| A file or module too large or mixed | 18 | No |
| Users pull in dependencies they do not need | 15 | In part. It needs outside libraries and package borders in the graph. |
| A rule in CI that keeps the structure | 13 | In part. It can check cycles. Other rules must be told to it. |
| A cycle that broke something: a crash, a failed import or build | 12 | In part. It sees the cycle, not whether load order will trip on it. |
| Code extracted so others can use it | 11 | In part |
| Easier to read, "a better place" | 8 | No |
| Duplicated code or definitions | 7 | No |
| A library hidden behind the project's own interface | 5 | In part. It sees imports, not types that leak through signatures. |
| Speed of build, type check or run | 4 | In part |
| Startup time, lazy loading | 4 | In part |
| Size of bundle or binary | 4 | In part |
| Testability | 3 | In part |
| A planned change that the clean-up prepares | 3 | No |
| No motive given | 10 | |

The pull requests seldom say what the cycle cost. The tracking issues behind
them do. Grafana's says circular dependencies "negatively impact our tooling
and developer feedback loops" and names test startup, test isolation and
watch mode (grafana/grafana issue 117123). MetaMask's calls them "a
significant impediment to performance, developer velocity, and
maintainability" (MetaMask/metamask-extension issue 29736).

Wan, Zhang, Xia, Jiang and Lo (2023, ESEC/FSE, full) interviewed 32
practitioners from 21 organisations. Their troubles with architecture were
mostly management, documentation, tooling and process. They said that measures
matter and that the ones they have are shallow and miss the deep problems. In
interviews with 19 engineers, the first barrier to checking code against its
architecture was that the effect of a breach is hard to quantify (Ali and
others 2018, full).

Two things stand out. Maintainers name what breaks or slows their own tools:
a load order that crashes, a type checker that takes too long, a bundle that
carries everything. The literature measures defects and effort across a whole
system. These are different outcomes, and the first kind is easier to check.
And 13 pull requests answer the problem with a rule in CI. That is meaning 6:
the maintainers wrote the intent down.

## What ascore covers

The score is a weighted mean of seven parts, and an eighth, depth, that is
reported with no weight. The middle column says which meaning above the part
stands for. Our own checks are in `notes/journal.md`.

| Part | Weight | Stands for | Evidence in the literature | Our own checks |
| --- | --- | --- | --- | --- |
| Acyclicity: share of files in cycles | 22% | 3 and 5 | The best of the seven. In 17 Java applications a class in a cycle had 58.3% more defects with size controlled. Cycles go with failures and fix work in Windows and at Google. In 1,717 projects, files in file-level cycles drew a share of change close to their share of files (medians 7.98% and 6.31%), and so did files in package cycles (26.06% and 27.78%); size was not controlled and the outcome is churn, not defects (Liu and others 2024, full). The best level is not settled, and no study shows that removing cycles lowers defects or effort. One exploratory study of two Java systems, with its authors' own detector, saw method run time fall by up to 47% and memory by up to 20% after class cycles were removed (Fontana and others 2023, full). | The widest. 81 TypeScript, 84 Python and 92 Rust pull requests, ten known restructurings, and a comparison beside other tools. |
| Coupling: one minus the root of propagation cost | 17% | 3 | Mixed. For it: MacCormack and Sturtevant, Sturtevant, Google. Against: it is sensitive to size, it stood still through one refactoring that developers valued, and in the 17 Java applications its coefficient was negative once cycles and fan-out were in the model. | Never alone. Only the test of removing one part at a time. |
| Modularity: Newman's Q over the folder tree | 17% | 4 | No study links Q to defects or effort. One pilot, on nine systems with no control for size, set package Modularization Quality against bug counts and found correlations of both signs (−0.88 to 0.90), so no direction is known (Le and Medvidovic 2016, full). In 100 Java libraries package structure was mostly far from optimal cohesion and coupling, and most of 29 surveyed developers said other properties guide their packages too (Candela and others 2016, full; self-report). In seven Java systems 40% of intended refactorings made package cohesion or coupling worse. It is a stand-in for meaning 4 with no outcome behind it, and its folders may not be the system's components: in four systems whose engineers confirmed the architecture, 33% to 92% of components did not match a package or directory (Garcia and others 2013, ICSE, full). | Never alone. |
| Fan-out: imports above 15 per file | 13% | 3 and 5 | Indirect. It is close to coupling between objects, which predicts faults mostly through size, and to the hub-like smell. In one direct comparison file size beat fan-out. In 17 Java applications one standard deviation of fan-out went with 35.3% more defects, size controlled. | Never alone. The journal does not say why the budget is 15. |
| Boundaries: edges that break declared rules | 11% | 6 | The idea is sound: it is the reflexion model, and the only way to measure erosion as defined. No study of outcome was found. | None against real pull requests. |
| Dead code: unused exports and unreachable files | 11% | None of the seven. It is a measure of upkeep, not of structure. | This search did not cover it. One link turned up: 40% of two-class cycles that developers broke were broken by removing unused code. | None against real pull requests. |
| Main sequence: distance from Martin's line | 9%, 0% in Python | 4 | The weakest. In 1,141 Java projects the share of defects left open was lowest at a distance near 0.3 and higher on both sides, the ideal of zero included (Hansen, Jónasson, Neukirchen 2009, full). In four Java systems, comparing components of similar size, defective ones lay farther from the line in three; the size of the effect ranged from several times more defects to fewer (Petrić and others 2020, full). On Eclipse, models built from a selection of Martin's package metrics, the number of classes among them, predicted faults better than two other suites (Elish and others 2011, full; one system, size not controlled). The pre-release models kept the number of classes and efferent coupling; the post-release ones added instability and distance. Alone, distance correlated 0.09 and 0.12 with faults, against 0.49 and 0.45 for the number of classes. | It fell more often than it rose in Python, 23 against 16, and it is zero in Python. |
| Depth: longest chain against a budget | 0% | None with evidence | None found. | Removed from the score on 15 December 2026. |

Three things follow.

The part with the most weight is the part with the most checks and the best
outside evidence. That is in order.

Two parts with 34% of the weight between them, coupling and modularity, were
never checked alone. The outside evidence for coupling is mixed. Modularity has
none, here or in the literature.

Dead code holds 11% of a number that is called a score of the import graph,
and none of the seven meanings covers it. Either the search missed the
argument for it or it answers a different question. That too is for an issue
of its own.

The main sequence has the weakest outside evidence and the worst record in
our own data. Whether it stays is a question for an issue of its own.

## What an import graph cannot show

| Side of architecture | Why the graph is blind to it | What it would take |
| --- | --- | --- |
| Whether the system fits its purpose | The purpose is not in the code | People |
| Whether the code keeps to its boundaries | The graph shows edges, not which were meant | The intent, written as rules. `ascore.toml` takes it, and then the graph is enough. |
| Whether the boundaries themselves are well chosen | Rules say what was meant, not whether it was wise | People |
| Dependencies that dynamic typing hides | In Python a file can use an object whose module it never imports. In 499 projects, 20.47% of dependent pairs of files were of this kind only (Jin and others 2022, *IEEE TSE*, full) | Source, with types inferred |
| Coupling that leaves no import: files that change together | No edge joins them | Git history |
| A file that is too long or holds several subjects | It is inside one node | Source, read below the level of imports |
| Duplicated code | Copies do not import each other | Source, by comparing text or syntax trees |
| A concern spread over many files | No edge says which files serve one purpose. In three Java systems scattering went with defects beyond size (Eaddy and others 2008, full) | A person mapping concerns to code |
| Types of a library leaking through a project's own interfaces | An import says a file uses a library, not where its types travel | Source, with types resolved |
| How data is laid out and who owns it | Schemas and state are not imports | Source in part; people for ownership |
| Behaviour at run time: load order, startup, speed | The graph is static | Running the code |
| How services and processes are split | Calls over a network are not imports | Deployment files, traces |
| Who works on what, and whether teams can work apart | Not in the code. In Windows Vista and 7 the number of minor contributors added much to explained failures beyond size, churn and complexity (Bird and others 2011, full, one company) | History, tracker, organisation chart, or a survey |

## What could be measured next

The order is by how well each can be checked against cases with a known
effect, not by how much it would matter. Each would have to become a part of
the one number, or stay out.

1. **Check the parts already in the score, each alone.** This needs no new
   measure and the cases are on disk. For each part, on each existing set,
   count how often it rises on the pull requests chosen as clean-ups and how
   often on the controls, as was done for the whole score. Then do the same
   for plain counts of files and of edges, and see whether the part tells the
   two groups apart better than the counts do. This is a first look and not a
   validation: the sets were chosen by title, and a count is a crude control
   for size. Modularity and the budget of 15 come first, since nothing
   supports them yet.

2. **Check boundaries against rules that maintainers wrote.** Many repositories
   carry a rule file for dependency-cruiser, import-linter, tach or
   go-arch-lint. The file is intent that the owners declared. A rule file can
   still misstate the intent: in one study, rules written from the architects'
   descriptions first reported many violations that an architect did not
   recognise, and had to be refined (Terra and others 2013, full). The check is
   of agreement: given the same rules, does ascore's part fall on the commits
   where the owners' own tool reports a new violation, and rise where one is
   fixed? This shows that the part reads declared rules as their authors do.
   Review comments that name a violation are a second source of such cases: in
   one study about 90% of them were followed by a fix. Finding them
   automatically still needs a person to check: F1 above 0.8 on a balanced
   sample fell to 0.66 or less when violations were rare (Li and others 2026,
   full). The check does not show that the rules were wise or that keeping them
   paid, and our own sample warns of it: 13 pull requests add such a rule and
   few say what the breach had cost. Static source is enough.

3. **Count specific structures, not only averages.** The start-up case shows
   an average standing still while counts of cliques and crossings fell. One
   structure has outcome evidence and can be read from source: faulty
   inheritance, a parent class that depends on its child or a client that
   uses both, which the Google study found significant. It needs class
   declarations, not only imports. A second, the file that many
   import and that imports many itself, is in the smell catalogues and has
   no outcome evidence of its own. A pull request with a known effect is one
   that turns such a dependency around or splits such a file. A set would
   have to be collected.

4. **Evenness of size.** Eighteen of our pull requests name a file or module
   that grew too large, and one study found evenness of component size to
   agree with experts. The set of file splits in `notes/calibration` gives
   cases. Three cautions. That study took components as the architects named
   them, and a folder is not known to be one. The search for files that hold
   two modules failed in issue 51. And size is what every other tool already
   counts. Static source is enough.

5. **Outside libraries.** Maintainers name it: 15 pull requests about
   unwanted dependencies and 5 about hiding a library. Five measures of it
   failed on 30 December 2026. Cases exist. It waits for a statement of the
   properties the measure must have.

6. **Co-change across modules.** It has the best outcome evidence of any
   candidate and the worst fit to our method, so it is last. A single pull
   request cannot move a measure of history. A check would need a fixed rule
   for the window of commits on each side of a restructuring, enough commits
   in each, and a way to tell the restructuring's effect from other work
   going on at the time. Fifteen known restructurings are too few for that.
   It would also make the score depend on how much history is present, which
   a shallow clone in CI does not have. Git history is enough.

Out of reach of a tool: fit to purpose, whether teams can work apart in the
sense the DORA reports measured, and whether a boundary is where it should be
when nobody wrote down where that is.

## Working material

The folder `good-architecture/` beside this note holds what it was built from:
the reading files with a link for every source, the list of papers still to
fetch, the 134 pull requests with their quotes, and the seeds, the ranked list
and the script of the citation walk.

## Limits of this note

Four readers on a mid-sized model searched and read the literature and one
sorted the pull requests. About half of the sources were at first checked at
the abstract only. Five more readers then tried 111 papers in full, read 64
and did not reach 47. Of the 144 rows of the register, 10 still rest on an
abstract alone, and each is marked. `good-architecture/wanted.md` lists the 29
that are still unread. A further reader checked seventeen of the claims that
carry the most weight against the papers and corrected five. A model of
another family reviewed the conclusions, and its nine objections changed the
short answer, the table of what ascore covers and the order of the candidates.
The first walk of the citation graph was cut short by a limit of the service
and nobody saw it; a review of the pull request did, and the second walk is
the one described above. The levels in the register were set by one reader.
The counts of pull requests by motive come from one reader with no second. The
searches were wide and not systematic, so "we found none" is the most this
note can say of any absence. They did not cover dead code, duplication or
complexity inside functions.

## Register of sources

Design and level are as defined above. Read: F is full, A is abstract, M is
memory. A level followed by a reason was lowered for that reason.

| Source | About | Design | Level | Read |
| --- | --- | --- | --- | --- |
| Radjenović and others 2013 | Class metrics and faults, 106 studies | SR | A | F |
| Soliman and others 2025 | Mining repositories for architecture, 151 studies | SR | A; maps what is studied, pools no effect | F |
| Baabad and others 2022 | Metrics of erosion, 43 studies | SR | A; an inventory, silent on strength | F |
| Li, Liang, Soliman, Avgeriou 2022 | Erosion, 73 studies | SR | A | F |
| Mondal and others 2022 | Detecting architectural change, a survey | ARG | C | A |
| Tiwari, Rathore 2018 | Coupling and cohesion metrics, mapping of 137 papers | SR | A; pools no effect | F |
| Colfer, Baldwin 2016 | Organisation and technical dependencies, 142 studies | SR | A | F |
| Baabad and others 2020 | Architecture degradation, 74 studies | SR | A; maps the field, pools no effect | F |
| MacCormack, Sturtevant 2016 | Coupling and defect work, size controlled | CASE | B | F |
| Cai and others 2025 | 1,252 projects at Google | MULTI | B; one company, kept at B for its size and controls | F |
| Cataldo and others 2009 | Co-change against syntactic dependencies | CASE | B | F |
| Kouroshfar and others 2015 | Co-change across module borders, size controlled | CASE | B | F |
| Kouroshfar 2016, dissertation | Co-change across recovered and random module borders, size controlled | CASE | B | F |
| Paixão and others 2021 | Refactoring intent against package metrics | CASE | B | F |
| Pantiuchina, Lanza, Bavota 2018 | 1,282 commits against class metrics | MULTI | B | F |
| D'Ambros, Lanza, Robbes 2009 | Co-change and defects | CASE | B | F |
| Lutellier and others 2015 | Accuracy of architecture recovery | CASE | B | F |
| Li, Liang, Avgeriou 2023 | Violations named in code review | CASE | B | F |
| Tahir and others 2021 | Class size as a confounder | MULTI | B | F |
| MacCormack, Baldwin, Rusnak 2012 | Organisation and modularity, matched pairs | CASE | B | F |
| Hansen, Jónasson, Neukirchen 2009 | Martin's distance, 1,141 projects | MULTI | B; the outcome is a weak one | F |
| Zhou and others 2014 | Class size as a confounder | CASE | B | F |
| Premraj, Herzig 2011 | Replication of network measures | CASE | B | F |
| Candela and others 2016 | How developers modularise | MULTI | C; self-report, no outcome | F |
| Zimmermann and others 2005 | Co-change to guide changes | CASE | B | F |
| Sosa, Mihm, Browning 2013 | Cycles, fan-out and defects, size controlled, 17 applications | MULTI | B | F |
| Gong and others 2022 | Graph measures added to code metrics | CASE | B | F |
| Feng and others 2024 | How developers break two-class cycles | MULTI | C; no outcome | F |
| Zhang 2009 | Lines of code and defects | CASE | B | A |
| Oyetoyan, Cruzes, Conradi 2013 | Defects in cycles | CASE | B; size handled only by defects per line, mixed | F |
| Cui and others 2020 | Architectural changes in commits | MULTI | C; describes code, no outcome | F |
| Bavota and others 2015 | Refactoring and class metrics | CASE | B | F |
| Stroggylos, Spinellis 2007 | Refactoring commits and class metrics | CASE | B | F |
| Petrić, Hall, Bowes 2020 | Martin's metrics and defects, four Java systems | CASE | B | F |
| Zhan and others 2025 | Predicting how much a commit changes architecture | MULTI | B | A |
| Rodrigues, Marques Neto 2026 | Smells in code written by language models | EXP | C; authors' tool, no outcome, no size control | F |
| Tosun and others 2009 | Network measures against code metrics | CASE | B | F |
| Sjøberg and others 2013 | Code smells and timed effort, size controlled | CASE | B | F |
| Oliva, Gerosa 2011 | Structural against logical dependencies | MULTI | C; no outcome | F |
| Garcia, Krka, Mattmann, Medvidovic 2013 | Architectures confirmed by engineers, four systems | CASE | B | F |
| Ma and others 2016 | Network measures and faults, 11 projects | MULTI | B | A |
| Bacchelli, D'Ambros, Lanza 2010 | Classes discussed in e-mail and defects | CASE | B | F |
| Majumder and others 2022 | History against code metrics, 700 projects | MULTI | B | F |
| Chowdhury and others 2022 | Method metrics and maintenance after size, 47 projects | MULTI | B | F |
| Ouellet, Badri 2024 | Graph centrality added to class metrics | CASE | B | F |
| Eaddy and others 2008 | Scattered concerns and defects, size controlled | CASE | B | F |
| Logemann and others 2026 | How file trees change, 94,247 repositories | MULTI | C; no outcome | F |
| Li, Liang, Avgeriou, Wang 2026 | Finding violation comments automatically | CASE | B | F |
| de Silva, Balasubramaniam 2012 | Controlling erosion, a survey | ARG | C | A |
| Oyetoyan and others 2015 | Cycles and change | MULTI | C; no size control | F |
| Amaral and others 2020 | Co-change and defect density | MULTI | C; no size control | F |
| MacCormack, Rusnak, Baldwin 2006 | Propagation cost, Linux and Mozilla | CASE | C; two systems, no outcome | F |
| Sturtevant 2013 | Complexity, defects, turnover | CASE | C; one firm | F |
| Zimmermann, Nagappan 2006 and 2008 | Cycles and network measures, Windows | CASE | C; one system, no size control in 2006 | F |
| Schröter, Zimmermann, Zeller 2006 | Imports predict failures, Eclipse | CASE | C; one system, no size control | F |
| Schwanke, Xiao, Cai 2013 | Size against fan-out and fan-in | CASE | C; one system | F |
| Nagappan, Ball, Zeller 2006 | No one metric set fits all | CASE | C; one company, no size control | F |
| Nagappan, Murphy, Basili 2008 | Organisation predicts failures, Vista | CASE | C; one product | F |
| Cataldo and others 2006 | Coordination and resolution time | CASE | C; one project | F |
| Basili, Briand, Melo 1996 | Class metrics, student systems | CASE | C; no size control | F |
| El Emam and others 2001 | Size confounds class metrics | CASE | C; one system | F |
| Subramanyam, Krishnan 2003 | Class metrics after size | CASE | C; one company | F |
| Mo and others 2016 | Decoupling level | MULTI | C; authors' tool | F |
| Mo and others 2021 | Six anti-patterns, 19 projects | MULTI | C; authors' tool, outcome inside the measure | F |
| Xiao and others 2014, 2016, 2022 | Design rule spaces, architectural debt | CASE, MULTI | C; authors' tool, outcome inside the measure | F |
| Mo and others 2018 | The same tools at ABB | CASE | C; one company, self-report | F |
| Wong and others 2009 | Design rule layers and parallel work | CASE | C; one system | F |
| Nayebi and others 2019 | A refactoring before and after | EXP | C; one company, no control | F |
| Le and others 2021 | Smells predict issues | MULTI | C; no size baseline | F |
| Le and others 2015; Behnamghader and others 2017 | How much architectures change | MULTI | C; no outcome | F |
| Zhong and others 2025 | Misplaced pairs of files | MULTI | C; authors' measure, no size control | F |
| Sas and others 2022, industrial | Smells in nine C and C++ projects | CASE | C; one company, interviews | F |
| Sas and others 2022, open source | Smells and change, 31 systems | MULTI | C; authors' tool | F |
| Fontana and others 2019 | Smells of two kinds are independent | MULTI | C; authors' tool, no outcome | F |
| Sharma, Singh, Spinellis 2020 | Design and architecture smells | MULTI | C; authors' tool, no outcome | F |
| Garcia, Ivkovic, Medvidovic 2013 | Accuracy of six recovery techniques | CASE | C; authors' own technique among them | F |
| Isong, Ekabua 2013 | Class metrics and fault-proneness, a review | SR | A | A |
| Evanco 2003 | A comment on the control for class size | ARG | C | A |
| Melton, Tempero 2007 | How common cycles are | MULTI | C; no outcome | F |
| Jin and others 2020 and 2022 | Dependencies that Python's typing hides | MULTI | C; authors' tools, no size control | F |
| Lefever and others 2021 | Six debt tools disagree | MULTI | C; authors own one of the tools | F |
| Lagerström and others 2017 | Coupling and vulnerabilities, Chromium | CASE | C; one system | F |
| MacCormack and others 2007 and 2015 | Coupling, survival of files, cost of change | CASE | C; one company each | F |
| Oyetoyan 2013 and 2015 | Cycle size and defects; how seldom cycles break | CASE | C; no size control | F |
| Yang and others 2016; Zimmermann and others 2011; Cui and others 2019 | Dependence clusters, neighbourhoods, several structures | CASE, MULTI | C; no size control | F |
| Pisch and others 2024 | M-score, a modularity measure | MULTI | C; authors' measure, no size control | F |
| Wu and others 2018 | A smell index at Huawei | MULTI | C; one company, authors' tools | F |
| Li, Soliman, Liang, Avgeriou 2022, ICSA | Erosion named in code review | CASE | C; one organisation | F |
| Jolak and others 2025 | Smells and maintainability | CASE | C; no size control, preprint read | F |
| Roveda and others 2018 | A debt index | MULTI | C; no size control, authors' tool | F |
| Gall, Hajek, Jazayeri 1998 | Co-change in one system | CASE | C; one system | F |
| Bouwers and others 2011 | Component balance and experts | CASE | C; one firm, 14 points | F |
| Bijlsma and others 2012 | A vendor's rating and issue speed | MULTI | C; authors sell the model, no size control | F |
| Tornhill, Borg 2022 | Code health, 39 code bases | MULTI | C; authors sell the tool | F |
| Elish and others 2011 | Martin's metrics and defects, Eclipse | CASE | C; one system, no size control | F |
| Bird and others 2011 | Ownership and failures | CASE | C; one company | F |
| Korson, Vaishnavi 1986 | Modular against monolithic, small programs; an external replication of one of its experiments did not reproduce the result (Daly and others 1994, abstract) | EXP | C; one small program per task | A |
| Bass and others 2006; Nord and others 2009 | What ATAM evaluations find | CASE | C; the method's owner | F, A |
| DORA 2017 to 2019; Forsgren, Humble, Kim 2018 | Loosely coupled teams and delivery | MULTI | C; self-report | F, A |
| Wan and others 2023; Li and others 2021; Martini and others 2018 | What practitioners say | ARG | C | F, F, A |
| Parnas 1972; Stevens, Myers, Constantine 1974; Baldwin, Clark 2000; Conway 1968; Perry, Wolf 1992; Martin 2002 | The founding arguments | ARG | C | mixed |
| Chidamber, Kemerer 1994; Garcia and others 2009; Murphy and others 1995; Nord and others 2012 | Definitions of metrics, smells, methods | ARG | C | mixed |
| ISO/IEC 25010; Kazman, Klein, Clements 2000; Bass, Clements, Kazman 2021 | Standards and methods | ARG | C | mixed |
| Briand and others 2000 | Coupling, inheritance and size, eight student systems | CASE | C; students, one setting | F |
| Le and others 2018 | Smells, issues and effort, 8 systems | CASE | C; authors' tool | A |
| Bavota and others 2013 | Developers' ratings of coupling | CASE | C; self-report | F |
| Oliveira and others 2019 | Moving methods by co-change | ARG | C; authors' tool, outcome inside the measure | F |
| Macia and others 2012, AOSD | Code smells against violations architects confirmed | CASE | C; no size control | F |
| Macia and others 2012, CSMR | Code smells as signs of degradation | CASE | C; no size control | F |
| Eick and others 2001 | Code decay in one telephone switch | CASE | C; one system | F |
| Bird and others 2009 | Dependencies joined with who changed what | CASE | C; no size control | F |
| Feng and others 2019 | Hotspots found from issue fixes, 21 projects | MULTI | C; authors' own method | F |
| Jaafar and others 2015 | Dependencies on anti-patterns and faults | CASE | C; no size control in the main odds ratios | F |
| Cui and others 2022 | Bug fixes that change dependencies, 157 projects | MULTI | C; no size control | F |
| Revelle, Gethers, Poshyvanyk 2011 | Coupling between features | CASE | C; no size control | F |
| Wong and others 2011 | Modularity violations found from co-change | CASE | C; authors' tool | F |
| Sangal and others 2005 | A dependency matrix with design rules | ARG | C; authors sell the tool | F |
| Parnas 1994 | Software aging | ARG | C | F |
| Oyetoyan, Cruzes, Conradi 2014 | Components in cycles turning defective, four systems | CASE | C; no size control | F |
| Oyetoyan, Cruzes, Thurmann-Nielsen 2015 | A tool that finds where to cut class cycles | ARG | C | F |
| Pandini and others 2026 | Language models advising on cycles | ARG | C; opinion | F |
| Shin and others 2009 and 2012 | Call structure against history, two industrial systems, journal version 2012 | CASE | C; one company assumed | A |
| Vasa 2010 | Incoming dependencies and change, 40 systems | MULTI | C; no size control | F |
| Navas-Sú, González-Torres 2022 and 2023 | Metrics of indirect coupling | ARG | C | A, F |
| Liu and others 2024 | Anti-patterns and churn, 1,717 projects | MULTI | C; authors' tool | F |
| Ali and others 2018 | How 19 engineers check code against architecture | ARG | C; opinion | F |
| Silva 2025 | Rule violations and size, five services | CASE | C; one company | F |
| Storck, Eisenreich, Wagner 2026 | Intended architecture drawn from work items | ARG | C; opinion | F |
| Fontana and others 2023 | Smells removed, run time and memory before and after | EXP | C; authors' detector, two systems | F |
| Mo and others 2013 | Smells as patterns over a dependency model | ARG | C | F |
| Chaniotaki, Sharma 2021 | How smells concentrate in packages | MULTI | C; an author owns the detector | F |
| Sas, Avgeriou, Fontana 2019 | How long smells last, 14 projects | MULTI | C; authors' detector | F |
| Shahbazian, Nam, Medvidovic 2018 | Issues that will change the architecture | CASE | C; labels from the authors' own measures | F |
| Terra and others 2013 | Recommending repairs for violations | CASE | C; authors' tool | F |
| Ernst and others 2017 | Which rules of quality tools are about design | ARG | C | F |
| Spinellis and others 2024 | Existing quality and later changes, 122 projects | MULTI | C; the outcome is a later value of the same measure | F |
| MacCormack and others 2017 | Coupling between applications and their cost | CASE | C; no size control, one company | F |
| Lagerström and others 2019 | Coupling between applications and cost of change | CASE | C; one company, self-report | F |
| Bochicchio and others 2025 | Smells and co-change, 118 projects | MULTI | C; authors' tool | F |
| Le, Medvidovic 2016 | Package Modularization Quality and bug counts, a pilot on nine systems | ARG | C; a proposal | F |
| Roveda 2018, thesis | Detecting and indexing architectural smells | MULTI | C; authors' tool, no outcome | F |
| Zazworka and others 2013 | Four ways to find technical debt, Hadoop | CASE | C; one system | F |
| Mo and others 2018, ICPC | Feature decoupling level, 17 projects | MULTI | C; authors' measures, no outcome | F |
| Lee and others 2021 | Shapes of the network of developers and functions, four systems | CASE | C; no size control | F |
