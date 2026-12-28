# 1699 — Companion tests are found by the names people use

Status: OPEN.

Milestone: 1.0.4

## Outcome

FDA's companion test list is found by the names people use, for drugs and for markers.

## Why

With 1.0.3, at `--source fda-cdx`:

- Drugs without FDA's four-letter ending give 0: `trastuzumab deruxtecan` (Enhertu has 9), `amivantamab` (3), `cemiplimab` (2), `mirvetuximab soravtansine` (1).
- Markers: `MSI-H` gives 0 and `MSI-High` 6; `BRCA` gives 0 while 14 rows name BRCA1 or BRCA2; `CLDN18.2` gives 0 while FDA writes "Claudin 18 (CLDN18)".

## Cause

Whole-word matching in crates/biomcp-adapters/src/fda_cdx/biomarker.rs, where a hyphen is part of a word. Help comes only for names that HGNC knows (crates/biomcp-query/src/diagnostic/companion.rs, near line 200).

## Change

- A drug name matches with or without its ending, by the same function that 1694 uses. One function, not a second one.
- A marker that finds nothing gets the list's own values that it can mean, and is searched if there is only one. `BRCA` means BRCA1 and BRCA2 together, and the reply says so.

## Proof

- Every drug of the list, asked without its ending: found.
- The seven names above as cases, red before.
- `BRCA1` alone doesn't gain BRCA2.
