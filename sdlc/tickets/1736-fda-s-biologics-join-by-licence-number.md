# 1736 — FDA's biologics join by licence number

Status: OPEN.

Milestone: 1.1
Reader: yes, because a biologic could lose its companion test or its licence.

## Outcome

FDA's lists of biologics are joined by FDA's own licence number, not by hand-kept names.

## Problem

- `fda_cdx/row.rs` holds six spellings of the companion test list by hand, such as FDA's misprint "amivantamb". The next misprint answers 0 and `complete`.
- `purple_book/cber.tsv` holds 385 licence numbers, captured once, for products that Drugs@FDA doesn't hold. A product licensed later gets no explanation.

## Change

- The companion test list prints a BLA number for each drug. It is joined to the Purple Book's number at run time. Where no number joins, the name still counts, as today. Tried on December 31, 2026: all six are found by number; one row of Jemperli has a number that the Purple Book lacks.
- "In the Purple Book and not in Drugs@FDA" takes the place of the 385 numbers. Tried: it gives all 385 and 17 old withdrawn products.
- The six spellings, `cber.tsv` and what only they need are deleted.

What gives a drug its ingredients from the words of its name (`purple_book/stored.rs`) waits for the drug table.

## Proof

- Every companion test found by a drug's name today is found after: the whole list, compared by a program.
- Amivantamab, dostarlimab (Jemperli) and a biologic with a name FDA spells rightly.
- Three CBER products such as FluMist say what they say today, and one licensed after the old list was captured, if there is one.
- No request more for a reply that doesn't need it.
