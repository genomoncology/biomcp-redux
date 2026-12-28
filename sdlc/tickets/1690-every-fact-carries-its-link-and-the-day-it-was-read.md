# 1690 — Every fact carries its link and the day it was read

Status: OPEN.

Milestone: 1.0.4, every place where an answer of today lacks its link or its day

## Outcome

Every fact that an answer gives carries the link where a person can check it, and the day it was read.

## Why

"You can check every one" is what BioMCP promises. In a run on December 28, 2026, an agent wrote 275 linked cells from its replies. For approvals and companion tests it had to build links by itself or point to a list's front page.

## Change

- **Look first.** For every answer that the landscape prompt uses (trial search and get, drug search and get with approvals and label, companion tests, article search, gene), one table in this ticket: which fact, does the row have a link that opens the record itself, and does it have the day it was read or the source's own date.
- **Then mend the gaps.** A link is the publisher's own page for people, not our request address. It is in the row, also with `fields`, or can be asked for as a field in every row.
- A packed source gives the day of the copy.
- Known gaps, from a review of 1.0.3: no link in ClinVar search rows, the variant card, gnomAD, hotspots, Reactome pathways, study search, and the search rows of the Purple Book and Drugs@FDA; raw data instead of a page in the MyChem and MyDisease cards; no day of reading on gene, variant, disease and study cards; a stale local copy that doesn't say its day (`get gene BRAF gencc`, biomcp-fetch/src/data_age.rs near 337). First come FDA and trial answers, for 1.0.4; the rest goes into the next one if time runs out.
- ClinVar links carry a version (`?term=VCV000013961.143`), and NCBI's search finds 0 for that. Use the address of the variation itself.
- An empty answer is a fact too: "not found" carries the link of the publisher's own search or list for that question. In the measured run 25 of 105 cells were "not found" without a link, while an agent that asked the publishers itself linked them all.
- Where the publisher has no page for one record, the row says so and gives the closest one.

## Proof

- The table, before and after.
- A check over the saved replies: each kind of row in the table has its link and its day. Red when one is missing.
- Fifty links from real replies opened once: each shows the fact it stands beside. The five that a machine can't judge are read by eye.
- The replies grow by less than 5 percent.
