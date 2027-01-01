# 1750 — A brand that the Purple Book prints beside others is found

Status: COMPLETE.
Landed: d0d8925520731a1df0b19e99d841c15f5c9dbfed

Milestone: 1.0.5
Reader: yes, because a licensed product reads as not licensed.

Worth: A, wrong in the released version.
Files: `crates/biomcp-adapters/src/purple_book/`, cases. On main after 1736, which changes the same files; on the 1.0 line by itself.

## Outcome

A brand that FDA's Purple Book prints together with others in one cell is found by its own name.

## Problem

`search drug RhoGAM --source purple-book` answers 0, `complete`. FDA prints "Micrhogam, Rhogam" for BLA 103777. All 96 brands in such cells fail, Fluzone, NovoSeven, Gamunex-C and HyperRAB among them (November release, read on December 31, 2026). `get drug FluMist approvals` misses the note about CBER for the same reason.

## Change

- A brand cell with a comma is read as the several names it lists. The row keeps FDA's own cell.
- Where a comma belongs to one name, the cell as a whole is still found.

## Proof

- A whole source: every brand cell of FDA's file with a comma: each name in it finds its licence, and no other product. Every other brand answers as before.
- RhoGAM, Fluzone and Gamunex-C as cases: red before the change.

## Where this stands

- Changes: a brand cell with a comma also gives each name it lists, in one place that the search, the CBER note and the companion join read. The row keeps FDA's cell.
- Deleted: nothing.
- Proof: the trial over every name in FDA's shipped file now also asks each listed name, and wants its licence and no other.
- Files beyond the list, in `biomcp-query` and the DailyMed adapter: `label` and `label-history` of a brand of several ask DailyMed by the licence number. A set is the brand's when its title names the brand as whole words. If no title does, the reply is `partial`, names the licence and offers the sets by their titles. No set under the licence is `absent`.
- Any CBER product gets that second look for `label` once its own name finds nothing. Flublok was `absent` and now opens its label. Feiba's label history is headed FEIBA, not with FDA's whole cell.
- Held against DailyMed's list for all 97 names on December 31, 2026: `label-history` is right for all: 22 open their one set, 13 offer several, 41 offer the licence's sets, 21 have none. `label` is the same but for Flexbumin, Prolastin-C and Xyntha, where openFDA holds one of the brand's own labels and opens it, as in 1.0.4.
- Done: 97 names in 40 comma cells (39 licences) find their licence and no other; 96 found nothing before. No comma in the file belongs to one name.
- Not done: three cells list two brands another way: "Epogen/Procrit", "Zorbtive/Serostim" and "Proplex-T; Bebulin". A slash also stands inside one name, as in "Humulin 70/30", so FDA's file doesn't say which slash separates brands.
