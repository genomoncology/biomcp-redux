# 1711 — A year's new drugs are counted and filtered as FDA counts them

Status: OPEN.

Status: OPEN.

Milestone: 1.1

## Outcome

"Which new drugs did FDA approve in this year?" gets the right number and the right rows in one search, and nobody takes today's holder of a drug for the company that got the approval.

## Why

`search drug --source drugsfda --approved-from 2026 --approved-to 2026 --application-type nda,bla` says: "Of the 140 kept, 48 are new molecular entities, 33 are biologics." 13 of those biologics are Type 1 too. A reader who stops there reports 48. There is no filter, so an agent reads all 140 rows to find them.

Checked on December 29, 2026, against FDA's own list of new drugs of 1985 to 2025 (<https://www.fda.gov/drugs/drug-approvals-and-databases/compilation-cder-new-molecular-entity-nme-drug-and-new-biologic-approvals>): original approvals of class Type 1 or Type 1/4, NDAs and BLAs together, hold 1,341 of its 1,387 drugs in the right year. The yearly number is exact in 16 of 41 years and never off by more than two since 2004. The others are mostly old applications that Drugs@FDA no longer holds, such as Seldane.

The company in a row is the holder of today. Veppanu shows Rigel; FDA's approval letter names Arvinas.

## Change

- The sentence counts new drugs as one group: Type 1 and Type 1/4, NDAs and BLAs, with the two parts beside it. Then the other biologics, then the rest. The parts add up to the total.
- A filter on the same search keeps only these. The reply says by which rule, in FDA's words.
- The reply counts applications. FDA counts a drug once even if it has two applications, and the reply says so in half a sentence.
- For years before 2004 the reply says that Drugs@FDA no longer holds some of that time's approvals.
- The row's company says that it is today's holder. The company at approval stands in the approval letter; the `next` call to it is there if there is one.
- The day of the publisher's data stands at the top of the reply, not only in a notice.

## Not in this ticket

FDA's list as a source, a count over many years, vaccines and gene therapies (1695). The delay of the publisher.

## Proof

- 1985, 1996, 2018 and 2026: 27, 56, 60 and 62 applications, or the number of the day with the reason. Compare 2018 with FDA's list row by row: what is more, what is missing.
- The three of 2026 that are Type 1/4 are in: Idvynso, Zaynich, Lytenava.
- A biosimilar and a Type 5 are out.
- No field of today's reply goes away or changes its meaning.
