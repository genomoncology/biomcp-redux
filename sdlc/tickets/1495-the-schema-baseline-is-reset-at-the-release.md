# 1495 — The schema baseline is reset at the release

Status: OPEN.

## Outcome

Plan step Z-3: `release/schema-baseline.json` names the tagged release commit and the full schema count, `release/schema-reviews.json` is empty, and `release/qualification.md` has the step.

## Why

The schema baseline must describe the release, not an older commit.

## Starts from

The Z-3 section in `sdlc/records/2026-12-12-closing-classification.md`, `scripts/schema_release.py` and `release/qualification.md`. Runs last, after Z-1 and after core pins BioData's closing tag.

## Keeps

Every schema as released.

## Proof

`make schema-release-check` passes with zero reviews; the fast check.
