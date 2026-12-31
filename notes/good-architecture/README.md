# Working material for the note on good architecture

The note is `../good-architecture.md`. It is the corrected text. The files
here are what it was built from, kept so that the search can be repeated or
continued. Where a file here and the note disagree, the note is right.

| File | What it is |
| --- | --- |
| `reading-definitions-and-classic-metrics.md` | First keyword search: ISO 25010, the SEI, Parnas, coupling and cohesion, Martin's metrics, cycles, layers. One entry per source with the claim, the evidence and a link. |
| `reading-architecture-measures.md` | Second keyword search: design structure matrices, anti-patterns, smells, erosion, co-change, organisation, delivery, and tests against known refactorings. |
| `reading-citation-walk.md` | The first 22 papers found by walking the citation graph, each with its design and level, and four more found while reading them. |
| `reading-citation-walk-2.md` | Twenty more from the walk, read after the walk was repeated in full. |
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
