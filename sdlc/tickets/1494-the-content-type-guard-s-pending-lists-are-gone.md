# 1494 — The content-type guard's pending lists are gone

Status: OPEN.

## Outcome

Plan step Z-1 (`sdlc/planning/biodata-move.md`, Closing): `crates/biomcp/tests/ratchets/content_types/pending/` does not exist, the ratchet no longer reads it, and the repo's own records say what is true. The code to delete and the records to correct are listed under Z-1 in `sdlc/records/2026-12-12-closing-classification.md`.

## Why

Closing the BioData move: zero pending entries, and no machinery left for them.

## Starts from

The record's Z-1 section; after C1 to C5 land.

## Keeps

Rules 1, 2 and 4 of the guard, and `wrappers.txt`.

## Proof

`make ratchets`, `make docs-check`, the fast check.
