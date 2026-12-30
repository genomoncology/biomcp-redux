# 1693 — A table shows what the other names of a drug find

Status: WITHDRAWN.

Reason: A measurement for each release, not a building ticket: goes on the release checklist

Milestone: 1.1

## Outcome

Before each release a small table shows, for 20 drugs, what ClinicalTrials.gov's own drug search finds, what BioMCP finds, and whether every extra trial is really about the drug.

## Why

A drug's first trials are often registered under its code name. Measured on December 28, 2026, with 1.0.3:

| Drug | Registry's own search | BioMCP | Extra trials that test the drug |
| --- | --- | --- | --- |
| Glecirasib | 8 | 17 | 9 of 9 |
| Daraxonrasib | 18 | 24 | 6 of 6 |
| Datopotamab deruxtecan | 52 | 55 | 3 of 3 |
| Olomorasib | 16 | 18 | 2 of 2 |
| Divarasib | 14 | 15 | 1 of 1 |
| Sotorasib | 73 | 75 | 0 of 2: both are studies of its companion test |
| Trastuzumab deruxtecan | 235 | 264 | 30, still to be read: some only mention it, some are observational |
| Adagrasib, zoldonrasib, calderasib | 40, 5, 15 | the same | none |

A careful agent types the code name itself, so that is the fair comparison. The registry's own search for `NAME OR CODE NAME`, same day:

| Drug | Name alone | Name or one code name | BioMCP |
| --- | --- | --- | --- |
| Glecirasib, JAB-21822 | 8 | 17 | 17 |
| Daraxonrasib, RMC-6236 | 18 | 24 | 24 |
| Olomorasib, LY3537982 | 16 | 18 | 18 |
| Divarasib, GDC-6036 | 14 | 15 | 15 |
| Sotorasib, AMG 510 | 73 | 75 | 75 |
| Datopotamab deruxtecan, Dato-DXd | 52 | 55 | 55 |
| Calderasib, MK-1084 | 15 | 18 | 15 |
| Zoldonrasib, RMC-9805 | 5 | 9 | 5 |

So BioMCP spares the asker from knowing the code name, and for calderasib and zoldonrasib it finds fewer than somebody who knows it. 1684 has to change the last two rows.

One trial that only the registry finds, NCT06686394 for trastuzumab deruxtecan, tests patritumab deruxtecan and trastuzumab. Leaving it out is right.

## Change

- One script that makes the table: drug, the registry's count by name and by name or code name, ours, each extra trial with what the drug does in it, each missing trial. The role comes from the registry's arms by all of the drug's names, short ones such as T-DXd included.
- Twenty drugs, new and old, small molecules, antibodies, cells and vaccines. The list is fixed, so that releases can be compared.
- It runs with the release checks, not with each change, because it asks the live registry.
- The table with its date goes into `sdlc/records`, and its totals into the release notes.
- The same comparison for articles (PubMed's own search) and variants (ClinVar's own), ten each. If BioMCP finds no more there, the record says so.

## Proof

- The numbers above come out again, apart from trials that the registry has added since.
- The 30 extra trials of trastuzumab deruxtecan read one by one: how many test it, how many only mention it. If many only mention it, a second ticket says how the reply tells them apart.
- Zoldonrasib and calderasib before and after 1684, which gives them their other names.

## Where this stands

Built with 1703 as one script, `scripts/name_table.py`; the first table is `sdlc/records/2026-12-28-names-found-1-0-3.md`. `table RUN --trials` lists every extra trial with the drug's part in it.

- All numbers above came out again on December 28, 2026.
- The 30 extra trials of trastuzumab deruxtecan, read one by one: 12 give it to their patients, 10 only observe patients, 8 only mention it.
- Articles were compared for 39 drugs: we find more for 23, the same for 11, fewer for 5. More isn't always better: `vusolimogene oderparepvec` brings articles about the gene RP1. Variants were compared for 7 at ClinVar: the same for 1, fewer for 3, none for 3 (1698).
- Not done: zoldonrasib and calderasib after 1684, and the totals in the release notes.
