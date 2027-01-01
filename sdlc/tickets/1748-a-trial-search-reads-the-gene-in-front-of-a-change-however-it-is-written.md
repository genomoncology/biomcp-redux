# 1748 — A trial search reads the gene in front of a change however it is written

Status: COMPLETE.
Landed: 6a6149842acfe86bcd026e7e3968394fd5ca45b0

Milestone: 1.0.5
Reader: yes, because trials are missed without a word.

Worth: A, wrong in the released version.
Files: `crates/biomcp-types/src/query/variant_terms.rs`, how a trial search reads `--variant` beside `--gene` (1702), cases. On main and on the 1.0 line.

## Outcome

`search trial --gene BRAF --variant` keeps every trial found by the change alone and every trial found by the joined text.

## Problem

`BRAF-V600E` and `braf v600e` find 317 trials and say that BioMCP knows no other spellings; `BRAF V600E` and `V600E` find 511 (December 31, 2026, 1.0.4 and biomcp.org).

## Change

When HGNC identifies the prefix as the separate gene (symbol or unambiguous alias, ignoring ASCII case), try the rest after a space, hyphen, colon or slash. If BioMCP reads it as a change or an exon, search the union of the full typed text and the search for the change alone, including its usual spellings and codon forms. Keep other names whole. Keep exact searches and page tokens unchanged.

## Proof

- Record CFTR:F508del, EGFR D770_N771insNPG and FGFR3-K650E. Keep NCT02272998.
- Compare counts with 1.0.4 and the bare change for substitutions, insertions, deletions, stops, unspecified changes, exons and aliases. Check the requests for all CIViC gene variants in all four joined forms.
- Keep HER2-low, AR-V7, BRAF-KIAA1549 and EML4-ALK whole.

## Where this stands

The first fix required alternate spellings and dropped the original text. Both searches now reach the registry together. The three new regressions failed before the fix and pass with it, including the check for NCT02272998. With FGFR3, the typed phrase and K650E each found two trials. Their union found three.

Across 2,086 CIViC rows, 17,354 requests checked both terms for 926 variant names, 734 protein descriptions and 865 coding descriptions. The other 888 names stayed whole. No recognized change lost either term. All four separators recovered the bare totals for all 18 losses in the 194-name comparison. Of those 194 names, 69 remained literal (67 compound descriptions, P772_V774insPHV and P551_E554delPMYE). All 69 returned zero both alone and after the gene. The code applies to 1.0.x. Take the refreshed variant-repeated-gene.yaml from main and omit this ticket.
