# Ascore: a very fast score for a repository's import graph

*Andrei Andreev, 22 December 2026*

A coding agent can open pull requests faster than I can read them. Each one
passes the linter, the type checker and the tests. None of those look at
what sits between the files: who imports whom. Two modules can come to import
each other through a third, and a helper can come to be imported by half the
code base, and no single pull request does it.

A reviewer used to catch that, because a reviewer carried the shape of the
code in their head. I do not know that agents make the shape worse. I
looked once, roughly, and the answer was not the one I expected; it is near
the end of this post. What I do know is that fewer people are watching.

So I want feedback for the agent one level above the linter. It should cost
about what a lint run costs, and it should come as text the agent can act on:
this import closes a cycle of 32 files, remove it, here is what that is
worth.

## There are tools for this

I am not the first to want it. madge and dependency-cruiser have found import
cycles in JavaScript for years. A newer wave gives the whole code base one
number or a list of structural findings: sentrux, fallow, architect, codeint,
smackdebt, unknot, trellis, archy and pyscn for Python, and others.
smackdebt describes itself as technical debt for coding agents.

I started one more, in Rust, called ascore. It reads the imports of
TypeScript, JavaScript, Python, Rust and Go and builds the graph of files.
From the graph it takes seven measures: files caught in cycles, modularity,
how much an average file drags along, files that import too much, and three
smaller ones. It prints their weighted mean as a number from 0 to 10,000.
`ascore findings` prints what lowers the number, as text made to be piped
into a model. `ascore compare` fails a pull request that adds a cycle or
drops the number by more than a margin.

What it is today: a score of the import graph. The "a" in the name stands
for architecture, and that promises more than the tool does. An import graph
is one side of an architecture. ascore does not see how data is laid out,
what happens at run time, or whether a boundary is in the right place.

Why it is worth having anyway: the import graph is the side that can be
measured exactly. The same tree gives the same number, with no model and no
network, in five languages. The four large repositories I timed take from
a tenth of a second to two seconds with their tests. And it is the side that
maintainers themselves clean up and announce, so the number can be checked
against what they say they did.

Where I want to take it: a score of architecture. That needs measures an
import graph cannot give. Each one should be checked against pull requests
with a known effect before it gets a weight. Of the seven measures ascore
has now, only the one for cycles has been.

You should know one thing about it before the numbers. The first commit is
from 14 December 2026, so it is days old, not years.

That is one more tool in a crowded row. Two things made me think it was worth
writing, and I measured both.

## It is fast, and that changes what you can ask

I [timed fifteen of these tools](../tooling.md#beside-similar-tools) on four
repositories, on one laptop, with hyperfine, 5 to 20 runs each. On microsoft/vscode, with no `node_modules`:

| Tool | What the run does | Time |
| --- | --- | ---: |
| ascore | import graph, cycles, score | 0.57 s |
| fallow | import cycles and boundaries only | 4.2 s |
| codeint | cycles, complexity, duplication, unused exports | 6.0 s |
| sentrux | import, call and inheritance graphs, score | 12.8 s |
| madge | import graph and a list of cycles | 54 s |
| dependency-cruiser | import graph and a cycle check | 114 s |

<img src="speed-vscode.svg" width="100%" alt="Bar chart of the time thirteen tools take to read microsoft/vscode: ascore 0.57 seconds, the next tool 4.2 seconds, dependency-cruiser 114 seconds">

Read it with care. The tools do different work, and some of them do more than
ascore in their seconds; the middle column says what. They also read
different files. By default ascore leaves test files out and takes 0.35
seconds; the 0.57 here is with tests, which is what the others read. ascore
held 313 MB at its peak and fallow 2.5 GB.

On Django, rust-analyzer and Kubernetes the order is the same. With tests
counted, ascore is 4 to 8 times faster than the nearest tool on each of the
four.

An agent can wait six seconds, so speed alone is not the point. The point is
what becomes cheap. Take a thousand commits of vscode. At half a second a
tree the measuring is ten minutes. At 4.2 seconds it is 70 minutes, which
still works. At 54 seconds it is 15 hours, and at 114 it is more than a day.
That is arithmetic, and it leaves the checkouts out. What I have run: sixteen
years of Flask, one point a month, in 43 seconds with the clone included.
Flask is small.

## Does the number mean anything?

A fast wrong number is worse than a slow one. So I tried to find out who is
right.

I collected merged pull requests from open-source projects. In 128 the title
says an import cycle was removed. In 61 the title speaks only of
documentation. The first kind should make a tool's number better. The second
should leave it alone. I wrote the rules down before running anything, and I
took the pull requests from repositories that ascore had never been tuned
on. Then I ran thirteen tools, ascore among them, on the tree before and the
tree after. [The tables for every tool](../../notes/similar-tools.md#on-pull-requests-with-a-known-effect)
are in the repository.

This is my test, on the subject where my tool puts its largest weight. Someone
who built a complexity tool would pick another test and I would lose it.

On documentation no tool moved, on any pull request it read.

On removed cycles, the count of pull requests where the tool's number got
better:

| Language | Pull requests | ascore | Next best |
| --- | ---: | ---: | --- |
| TypeScript | 43 | 27 | madge 25, sentrux 24 |
| Python | 41 | 18 | codeint 11 |
| Rust | 44 | 23 | deslop-please 22 |

<img src="removed-cycles.svg" width="100%" alt="Three bar charts, one for each language, of the count of pull requests on which each tool's number got better">

In Rust that is a tie. deslop-please could not read three of the pull
requests, and of those it read it got better on 22 of 41, against 23 of 43
for ascore.

Look at the size of the best numbers too. No tool got better on more than 27
of 43. Either a title is a poor label, or every tool misses real clean-ups. I
know some of each. Some of these pull requests remove a cycle that no reader
of static imports can see. And in TypeScript madge, sentrux, unknot and
smackdebt each got better on four pull requests where ascore stood still. I
have not read all the rest.

Some tools moved on fewer than ten. That does not make them wrong. These pull
requests are about import cycles, and a tool that weighs complexity or
duplication may be right about its own subject and sit still here. For the
same reason this test says nothing about six of ascore's seven measures.

Do the tools agree? Partly. ascore and another tool seldom moved in opposite
directions: never with madge in 41 pull requests, at most four times with any
tool but one. But often one moved and the other stayed. They are not
interchangeable.

## Where ascore lost

- It refused to give a number on 12 of the 189 pull requests. It does that
  when fewer than half of the files are connected by imports. sentrux,
  codeint and smackdebt gave a number every time. With the older sets
  counted, 20 repositories had a tree without a score, and I went through
  them. In eight, one folder that is not the program was
  to blame, most often Django migrations. In two, ascore reads the imports
  badly, and that is a bug I have not fixed.
- On an older set of Rust pull requests, two tools that simply count cycles
  got better more often than ascore: 63 and 55 of 91 against 51.
- In a large Rust tangle the first cuts do not move the score. The number of
  cycles falls, the share of files in cycles stays, and so does the number.
- Titles lie. One pull request called "fixed circular dependencies" added a
  cycle of twelve files. ascore's number fell there, and reading the diff
  showed it was right.
- My own comparison had a bug that made ascore look worse in Python than it
  is, and another that made madge look worse than it is. A code review found
  the second. Both are fixed and both are in the journal.

There are limits that no fix will remove. ascore sees only static imports.
Dependency injection and anything resolved at run time are invisible to it.
The number compares a repository with its own past and does not rank one
project against another. And a number given to an agent as a target will be
gamed: two files that import each other can be merged into one, and the cycle
is gone and nothing is better. So I give the agent the findings, which name
the import to remove, and keep the number for the check on the pull request.
I have not tested how well that holds.

## What I found when I looked at agents, and what comes next

Because a tree costs a fraction of a second, a repository can be measured at
every commit. On the charts I have drawn, the announced clean-ups show up.
cornerstone3D removed its circular dependencies in one pull request and the
line jumps. MetaMask did the same work over sixteen months and the line
climbs the whole way.

<p>
  <img src="../trends/clean-ups/cornerstone3D.svg" width="49%" alt="Score trend of cornerstonejs/cornerstone3D: the score jumps when the circular dependencies are removed">
  <img src="../trends/clean-ups/metamask-extension.svg" width="49%" alt="Score trend of MetaMask/metamask-extension: the score climbs through sixteen months of removing circular dependencies">
</p>

The same picture for six more repositories that many people know: Grafana,
Playwright, Excalidraw, xterm.js, mypy and Vue. Each chart has its own
zero and shows the change since the first month, so read the shape and not
the height. The first five are here because their maintainers announced a
clean-up, and orange marks it. There are [more of them](../trends/README.md),
the flat ones too.

<p>
  <a href="../trends/clean-ups/grafana.svg"><img src="../trends/clean-ups/grafana.svg" width="49%" alt="Score trend of grafana/grafana"></a>
  <a href="../trends/clean-ups/playwright.svg"><img src="../trends/clean-ups/playwright.svg" width="49%" alt="Score trend of microsoft/playwright"></a>
</p>

<p>
  <a href="../trends/clean-ups/excalidraw.svg"><img src="../trends/clean-ups/excalidraw.svg" width="49%" alt="Score trend of excalidraw/excalidraw"></a>
  <a href="../trends/clean-ups/xterm.js.svg"><img src="../trends/clean-ups/xterm.js.svg" width="49%" alt="Score trend of xtermjs/xterm.js"></a>
</p>

<p>
  <a href="../trends/python-clean-ups/mypy.svg"><img src="../trends/python-clean-ups/mypy.svg" width="49%" alt="Score trend of python/mypy"></a>
  <a href="../trends/core.svg"><img src="../trends/core.svg" width="49%" alt="Score trend of vuejs/core"></a>
</p>

Then I asked the question this post began with. I took the 200 most starred
TypeScript and Python repositories and measured one tree each December, from
2023 to 2026. 140 of them had enough connected files in all four. I expected
the score to fall in the last year. It did not. The median change was 0 in
the first year, 0 in the second and 15.5 points up in the third. In the 81
repositories that now hold a file of instructions for a coding agent, such as
`CLAUDE.md`, `AGENTS.md` or `.cursorrules`, the median for the last year was
89 points up. In the 59 without one it was 0. That was an older version of
ascore. The current one gives 13 for all, 78 and 0.

<img src="agents-pilot.svg" width="100%" alt="Median yearly change of the score in 140 repositories: near zero in every year for those without an agent file, 89 points up in the last year for those with one">

Do not read much into that. Repositories
with the most stars today are the ones that survived. A file of instructions
is a weak sign that agents write the code. And the repositories that have one
also grew faster: with growth accounted for, the last year cannot be told
from the first. [The plan, the data and the script](../../notes/calibration/agents-pilot/README.md)
are in the repository. It is the only evidence I have, and it does not say
that agents tangle code.

The next step is to do it properly: repositories where the share of agent
commits is known, and every commit measured, not one tree a year. I have not
done that. The tool is fast enough for it.

## Try it

```sh
uvx ascore .
uvx ascore findings . --limit 5
```

Everything above can be repeated. The protocol, the
lists of pull requests, every measured line and the scripts are in the
repository, with a journal of how the formula changed, dead ends included.

[github.com/drew2a/ascore](https://github.com/drew2a/ascore)

If the number disagrees with what you know about your own code base, I would
like to hear it. Those cases are how it got better so far.
