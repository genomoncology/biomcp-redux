# 1688 — A gene search also finds trials that name only the drug

Status: OPEN.

Milestone: next release, after 1684

## Outcome

A trial search for a gene can also find the trials that name only a drug against it, and says which rows came that way.

## Why

NCT07900789 is a Phase 3 trial of HRS-4642, a drug against KRAS G12D. Its record doesn't say KRAS, so a search for the gene misses it. A report made on December 28, 2026, found such trials only by searching about 190 drug names one at a time.

## Change

- An option on the trial search with `gene`: also search the names of the drugs that the NCI Thesaurus lists for that target. It is off unless asked for, because it widens the count.
- Each added row says "found by HRS-4642, a KRAS G12D inhibitor in NCI's vocabulary".
- The total counts each trial once. If the names don't fit in one request, the reply says how many were searched.
- Without the option, the `next` steps offer it when the gene has listed drugs.
- If NCI doesn't list the drug under that target, the trial still can't be found this way. The reply doesn't promise all.

## Proof

- KRAS finds NCT07900789 with the option, if NCI lists HRS-4642 under KRAS; if it doesn't, another real trial is the case and the ticket says so.
- Without the option, today's replies stay byte for byte the same.
- Ten added rows for each of KRAS, KIT and MET read by eye: the trial tests the drug.
