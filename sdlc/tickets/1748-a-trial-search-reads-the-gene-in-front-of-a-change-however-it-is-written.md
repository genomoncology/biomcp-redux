# 1748 — A trial search reads the gene in front of a change however it is written

Status: OPEN.

Milestone: 1.0.5
Reader: yes, because trials are missed without a word.

Worth: A, wrong in the released version.
Files: how a trial search reads `--variant` beside `--gene` (1702), cases. On main and on the 1.0 line.

## Outcome

`search trial --gene BRAF --variant` finds the same trials however the gene is joined to the change.

## Problem

`BRAF-V600E` and `braf v600e` find 317 trials and say that BioMCP knows no other spellings; `BRAF V600E` and `V600E` find 511 (December 31, 2026, 1.0.4 and biomcp.org).

## Change

- The gene's own name in front of the change, in capitals or not, with a space, a hyphen, a colon or a slash after it, is read as the gene named twice, by the parser that `get variant` uses.

## Proof

- The two spellings and `KRAS-G12C`, `kras g12c`, `EGFR:L858R`, `HER2-V777L`, recorded: red before the change.
- A whole source: every gene and protein change of CIViC's variants in the four spellings: each is read as the change alone. Counts in the handover.
- A variant whose own name begins with the gene, such as `BRAF-KIAA1549` or `EML4-ALK`, stays as it is.
