# 1701 — A listed choice is understood as its publisher writes it

Status: OPEN.

Milestone: after 1.1
Reader: yes, because a choice read as another one changes the answer.

## Outcome

A listed choice is understood with spaces, hyphens or underscores, as its publisher writes it.

## Why

With 1.0.3 these are refused, though each can mean only one listed choice: `Active, not recruiting`, `Not yet recruiting`, `expanded access` (the registry's own words), `protein-coding`, `systematic review`, `purple_book`, `openfda_label`, and the label sections `boxed warning`, `adverse reactions`, `drug interactions`.

## Cause

Two places ignore case only: crates/biomcp/src/grammar/choices.rs near line 65, and crates/biomcp-query/src/drug/openfda_label/section.rs near 61.

## Change

- Spaces, hyphens, underscores and commas don't matter when a choice is compared, in both places, by one function. If two listed choices would become the same, a test fails.
- `build` takes `hg19` and `hg38`. A distance with `miles` or `km` is taken; a bare number stays refused, and the refusal names both units.
- The reply shows the listed spelling, as today for upper and lower case. 1682 lands first; use its way of saying how a call was read.

## Proof

- Every listed choice of every command, written in the three ways: taken as itself.
- The refused examples above, red before.
