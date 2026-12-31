# Working material for the note on good architecture

The note is `../good-architecture.md`. It is the corrected text. The files
here are what it was built from, kept so that the search can be repeated or
continued. Where a file here and the note disagree, the note is right. Where
two reading files speak of the same paper, the later one read more of it:
`reading-browser-*` came after `reading-full-text-*`, and those after the
rest.

| File | What it is |
| --- | --- |
| `reading-definitions-and-classic-metrics.md` | First keyword search: ISO 25010, the SEI, Parnas, coupling and cohesion, Martin's metrics, cycles, layers. One entry per source with the claim, the evidence and a link. |
| `reading-architecture-measures.md` | Second keyword search: design structure matrices, anti-patterns, smells, erosion, co-change, organisation, delivery, and tests against known refactorings. |
| `reading-citation-walk.md` | The first 22 papers found by walking the citation graph, each with its design and level, and four more found while reading them. |
| `reading-citation-walk-2.md` | Twenty more from the walk, read after the walk was repeated in full. |
| `reading-full-text-1.md` | Third pass, batch 1: size as a confounder, network measures, cycles and Martin's metrics. Twenty papers, 11 read in full. Like the four below, it ends with what the note had to change, and those changes are applied. |
| `reading-full-text-2.md` | Batch 2: smells, erosion, co-change, ownership, architecture recovery and the 2017 DORA report. 22 sources, 12 read in full. |
| `reading-full-text-3.md` | Batch 3: organisation and structure, architectures confirmed by engineers, code decay and measures of history. 22 papers, 14 read in full. |
| `reading-full-text-4.md` | Batch 4: cycles, refactoring, prediction of defects and effort, and reviews. 23 papers, 11 read in full. |
| `reading-full-text-5.md` | Batch 5: degradation, violations of declared rules, how smells evolve, and coupling between whole applications. 24 papers, 16 read in full. |
| `reading-browser-1.md`, `-2.md`, `-3.md` | Fourth pass: the 48 papers still unread, tried through the owner's browser, open copies and the Internet Archive. 16 read in full, 32 not reached. Each file ends with what the note had to change, and those changes are applied, and with what stopped each route. |
| `reading-browser-4.md` | Seven of the unread papers, opened by hand in the browser first. Three read in full, four seen as a publisher's preview or abstract. |
| `wanted.md` | The 29 papers whose full text is still not reached, for a person to fetch, with what in the note rests on each. |
| `pull-request-motives.md` | What 134 pull requests from `../calibration` say they were for, sorted into themes, with quotes and the full list of pull requests read. |
| `citation-walk/seeds.txt` | The 46 titles the walk started from. |
| `citation-walk/seeds-matched.txt` | The OpenAlex record each title was matched to, and on the last line the count of works that passed. |
| `citation-walk/ranked.txt` | The 352 works with four or more paths from the seeds: paths, year, type, citations, title, venue, DOI. Those with five or more were screened by title. |
| `citation-walk/discover.py` | The script that made the two files above. |

The reading files mark each source as read in full, read at the abstract, or
cited from memory. A later check of seventeen claims corrected five, and
those corrections are applied here too.

To go on with the search: add titles to `seeds.txt`, run
`python3 discover.py 4 400` in `citation-walk/` with `OPENALEX_API_KEY` set,
check `seeds-matched.txt` for titles matched to the wrong paper, and read
what is new in `ranked.txt`. The 196 works with exactly four paths have not
been screened.
