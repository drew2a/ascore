# An experiment: charting a repository's import graph over its history

*Andrei Andreev, 23 December 2026*

On 14 December I started a small tool in Rust and called it ascore. It reads
the imports of a code base and builds the graph of files and gives the graph
one number from 0 to 10,000. A graph with fewer cycles gets a higher number.

The tool came out fast. It reads microsoft/vscode in half a second. So I ran
it on every month of a repository's history and drew the line. Then I drew
more of them. This post is those pictures.

It is an experiment. The tool is nine days old. The number scores the import
graph. Architecture is a larger thing, and the tool does not score it.

## The pictures

Each chart shows how the number changed since the first measured month. The
top panel is the number. The bottom panel is its parts. Each chart has its
own zero, so read the shape and leave the height alone.

I began with repositories whose maintainers had announced a clean-up. I
wanted to see if the line would notice. cornerstone3D removed its circular
dependencies in one pull request, and the line jumps. MetaMask did the same
work over sixteen months, and the line climbs the whole way. Orange marks the
announced work.

<p>
  <img src="../trends/clean-ups/cornerstone3D.svg" width="49%" alt="Score trend of cornerstonejs/cornerstone3D: the score jumps when the circular dependencies are removed">
  <img src="../trends/clean-ups/metamask-extension.svg" width="49%" alt="Score trend of MetaMask/metamask-extension: the score climbs through sixteen months of removing circular dependencies">
</p>

Here are six more that many people know: Grafana, Playwright, Excalidraw,
xterm.js, mypy and Vue. The first five announced a clean-up too.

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

There are [more of them](../trends/README.md), and the flat ones are there
too.

## Agents

Coding agents open pull requests faster than people read them. I wondered
what that did to the import graphs of popular projects. So I took the 200
most starred TypeScript and Python repositories and measured one tree each
December, from 2023 to 2026. 139 of them could be measured in all four and had
enough connected files.

I expected the number to fall in the last year. It rose. The median change
was 0 in the first year, 0 in the second and 13 points up in the third.

Then I split them. 80 repositories now hold a file of instructions for a
coding agent, such as `CLAUDE.md`, `AGENTS.md` or `.cursorrules`. Their
median for the last year was 78 points up. The other 59 have no such file,
and their median was 0.

<img src="agents-pilot.svg" width="100%" alt="Median yearly change of the score in 139 repositories: near zero in every year for those without an agent file, 78 points up in the last year for those with one">

Read it as a curiosity. The repositories with the most stars today are the
ones that survived. A file of instructions is a weak sign that agents write
the code. And the repositories that have one grew faster, and with growth
counted in, the last year looks like the first.
[The plan, the data and the script](../../notes/calibration/agents-pilot/README.md)
are in the repository.

## Why it is cheap

A tree costs a fraction of a second. I
[timed fifteen tools of this kind](../tooling.md#beside-similar-tools) on one
laptop. On microsoft/vscode, with the test files, ascore took 0.57 seconds
and the next tool took 4.2.

<img src="speed-vscode.svg" width="100%" alt="Bar chart of the time thirteen tools take to read microsoft/vscode: ascore 0.57 seconds, the next tool 4.2 seconds, dependency-cruiser 114 seconds">

The tools do different work, and some do more than ascore in their seconds.
What matters here is the arithmetic. Sixteen years of Flask, one point a
month, took 43 seconds with the clone. Flask is small. A thousand trees of
vscode would take ten minutes of measuring, with the checkouts left out.

## How far to trust the number

A little. Here is what I know.

I collected 128 merged pull requests whose title says an import cycle was
removed, and 61 whose title speaks of documentation alone. I ran thirteen
tools on the tree before and the tree after. On documentation every tool
stood still. On removed cycles ascore's number got better on 27 of 43 in
TypeScript, 18 of 41 in Python and 23 of 44 in Rust. That was the most in
each language, and in Rust it was a tie with deslop-please.

<img src="removed-cycles.svg" width="100%" alt="Three bar charts, one for each language, of the count of pull requests on which each tool's number got better">

It is my test, on the subject where my tool puts its largest weight.
[The tables for every tool](../../notes/similar-tools.md#on-pull-requests-with-a-known-effect)
are in the repository, and so are the places where ascore lost.

The number has seven measures inside it, and this test checked one, the
measure for cycles. ascore sees static imports. What a program resolves at
run time is hidden from it. It refuses to give a number when fewer than half
of the files are joined by imports, and it refused on 12 of those 189 pull
requests. How data is laid out and where a boundary belongs are outside its
sight. I want it to become a score of architecture. Today it scores the
import graph.

## Draw your own

The number, and what lowers it:

```sh
uvx ascore .
uvx ascore findings . --limit 5
```

A chart like the ones above, from a clone of
[github.com/drew2a/ascore](https://github.com/drew2a/ascore):

```sh
uv run tools/history/history.py https://github.com/vuejs/core
```

It reads TypeScript, JavaScript, Python, Rust and Go. Run it on a repository
you know. If the line shows something you remember, or misses it, open an
issue and show me.
