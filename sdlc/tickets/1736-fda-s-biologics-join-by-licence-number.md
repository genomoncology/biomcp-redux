# 1736 — FDA's biologics join by licence number

Status: COMPLETE.
Landed: fc3027492a125bdab178c96ee24fb22cd3b721a7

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

## Where this stands

Built on December 31, 2026. A fresh reader found the join right and two points to mend; both are mended here: the search without the Purple Book, and names that differ only by spaces or hyphens, which the join now compares as equal.

- **What changed.** `purple_book/licence.rs` joins by number. A companion row is found by a drug's name when the row prints a licence number that the Purple Book lists under that name. The six spellings are gone; the names a row prints still count.
- **The center comes from the Purple Book, not from "not in Drugs@FDA".** FDA's monthly CSV has a column Center, which the shipped copy had left out. Its CBER rows are the 385 numbers exactly, with the same names. The 17 extra products, such as Zenapax, stand under CDER and were withdrawn, so "Drugs@FDA excludes CBER-regulated products" would be false for them. The question whether Drugs@FDA lacks a product is asked where it was: after its own search found nothing. `cber.tsv` is gone.
- **Compared by program:** 1,921 names in the recorded list (244 rows) and 1,924 in the list of December 31, 2026 (246 rows). No test is lost. Added: "Erbitux" finds two rows that print only "cetuximab" with its number, and "trastuzumab emtansine" finds the four Kadcyla rows. A script that repeats the rule finds the same CBER product as the old list for all 1,626 names of the Purple Book.
- **Requests:** the same, request by request, for label history, approvals and label of Yescarta, FluMist, Keytruda, Humira and Zenapax.
- **Not as the ticket says:** `get drug FluMist approvals` answers `absent` without the note about CBER, before and after, since the Purple Book's name is "Flumist, Flumist Quad" in one cell.
- **Changed wording:** a joined row is explained by its licence, not by "FDA's list spells". The copy of the Purple Book is named by its release month, not by the day the old list was captured.
- **With the Purple Book turned off,** or with a copy that can't be read, only the names FDA's list prints are searched. The reply is then `partial` whatever its total, and says that rows printing the drug another way are missing.
- **No CBER product is newer than the old list** in FDA's November release, the newest out. A made-up later release proves that case.
