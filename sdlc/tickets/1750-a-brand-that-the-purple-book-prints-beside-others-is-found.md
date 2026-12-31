# 1750 — A brand that the Purple Book prints beside others is found

Status: OPEN.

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
