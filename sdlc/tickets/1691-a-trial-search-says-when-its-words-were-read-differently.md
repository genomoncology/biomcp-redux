# 1691 — A trial search keeps the plus or minus after a marker

Status: OPEN.

Milestone: 1.1
Reader: yes, because words read differently change which trials are found.

For 1.1. Cut on December 30, 2026 to its first rule. Two rules follow as tickets of their own once this has landed: other marks that the registry drops, such as the brackets in `RAS(ON)`, and gene symbols that are also words, such as `KIT`.

## Problem

`HR+/HER2- breast cancer` gives 637 trials at ClinicalTrials.gov, exactly what `HR HER2 breast cancer` gives. The registry drops both marks. HER2-negative becomes HER2, the opposite of the question, and the reply doesn't say so. `HER2+` gives 3,328 and `HER2-positive` 2,127. (Counts of December 2026.)

## The rule

A plus or minus right behind a marker's name is searched as `positive` or `negative`, and the reply says how it was read.

- It holds in every field of a trial search that takes free words, and for several markers in a row (`HR+/HER2-`, `ER+ PR- HER2-`).
- A minus counts only at the end of the marker, before a space, a slash, a comma, a bracket or the end. A hyphen inside a name stays: `PD-1`, `HER2-low`, `CD19-directed`, `COVID-19`.
- A plus between two words is no mark: `dabrafenib + trametinib`.
- Look first at how the registry's own query language asks for this, and whether trials write "HER2-negative", "HER2 negative" or "HER2-". A search that finds only one of the spellings loses trials: say which are covered, with counts.

## What must not change

A search without such a mark sends the same words and gives the same reply, byte for byte.

## Proof

- A whole source: every biomarker name in NCI's thesaurus that holds a plus, a minus or a hyphen, sent before and after. Each one read differently from how it is written is looked at.
- The two searches above and one with three markers, recorded: red before the change.
- For `HR+/HER2- breast cancer`, twenty rows read against their eligibility rules: how many are about HER2-negative disease before and after.
- Every name with a hyphen or plus listed above, unchanged.
