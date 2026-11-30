# 1311 — help-expectations-from-decisions

Status: OPEN.

Milestone: 10

## Outcome

Help-size ceilings encode the 9,000-byte cap ticket 1121 chose, and `scripts/refresh_help_cases.py` no longer overwrites description expectations or sets ceilings from measured output.

## Why

Finding F19 (expectations written from BioMCP's output) of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md).

## Evidence

- `scripts/refresh_help_cases.py` sets each help ceiling to the measured size plus 15% and overwrites description expectations with the output. The 9,000-byte cap ticket 1121 chose is encoded nowhere. Do not raise the cap; any help over it is shortened.

## Proof

- Proof: A test that fails when a help ceiling exceeds 9,000 bytes or when the refresh script rewrites an expectation; `make docs-check` passes.

## Starts from

- Starts from: `scripts/refresh_help_cases.py` and the help cases.

## Keeps

- Keeps: Help text content.

## Defers

- Defers: nothing.

## Changes

- Changes: `scripts/refresh_help_cases.py`, help cases.
