# Working material for the note on good architecture

The note is `../good-architecture.md`. It is the corrected text. The files
here are what it was built from, kept so that the search can be repeated or
continued. Where a file here and the note disagree, the note is right.

| File | What it is |
| --- | --- |
| `reading-definitions-and-classic-metrics.md` | First keyword search: ISO 25010, the SEI, Parnas, coupling and cohesion, Martin's metrics, cycles, layers. One entry per source with the claim, the evidence and a link. |
| `reading-architecture-measures.md` | Second keyword search: design structure matrices, anti-patterns, smells, erosion, co-change, organisation, delivery, and tests against known refactorings. |
| `reading-citation-walk.md` | The 22 papers found by walking the citation graph, each with its design and level, and four more found while reading them. |
| `pull-request-motives.md` | What 134 pull requests from `../calibration` say they were for, sorted into themes, with quotes and the full list of pull requests read. |
| `citation-walk/seeds.txt` | The 48 titles the walk started from. |
| `citation-walk/seeds-matched.txt` | The OpenAlex record each title was matched to. Four matched the wrong paper: the lines for social networking, refactoring adoption, the mapping of defect prediction, and the 2025 study of smells. |
| `citation-walk/ranked.txt` | The 70 works with four or more paths from the seeds: paths, year, type, citations, title, venue, DOI. |
| `citation-walk/discover.py` | The script that made the two files above. |

The reading files mark each source as read in full, read at the abstract, or
cited from memory. A later check of seventeen claims corrected five, and
those corrections are applied here too.

To go on with the search: add titles to `seeds.txt`, fix the four that
matched wrongly, run the script again, and read what is new at the top of
`ranked.txt`.
