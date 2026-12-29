# 1712 — An empty article search offers Europe PMC

Status: OPEN.

Status: OPEN.

Milestone: 1.1

## Outcome

When an article search for a drug finds nothing at PubMed, the reply offers the same search at Europe PMC, which also reads the text of open articles.

## Why

New drugs often have only a company code, and the first articles that name them do so in a table, not in the title or abstract. On December 29, 2026, `search article "HRS-7058"` found 0 at PubMed. With `--source europepmc` it found 2, one of which says "KRAS G12C Inhibitor (small-molecule)". The same for HMPL-A830 (0 and 1), INV-8989 (0 and 2) and BPI-572270 (0 and 1); GFH276 gave 1 and 4. The reply never mentions the other source.

## Change

- A search that finds nothing at PubMed has a `next` call with the same words and `source` europepmc, and one sentence says why: Europe PMC also searches the full text of open articles.
- For any words, not only for drugs of one target.
- Nothing is asked at Europe PMC without the reader's wish: no new request, no slower answer.

## Not in this ticket

Joining both sources. Showing the sentence that names the drug.

## Proof

- HRS-7058 and HMPL-A830 with recorded replies: the offered call, sent as it stands, finds the article.
- A search that finds something, and one at Europe PMC itself, stay as they are.
