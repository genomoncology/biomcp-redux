# 1316 — next-step-checks-cover-surfaces

Status: OPEN.

Milestone: 10

## Outcome

Next-step checks cover every surface: a check runs a sample of compact-catalog next steps, the advertised typed schemas keep `additionalProperties: false` so a wrong argument name fails, and command-line steps beyond usage corrections are run.

## Why

Section "Next steps on every surface" of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md).

## Evidence

- `typed_followups.rs` and `typed_replay.rs` check that a typed step names an advertised tool and fits its schema, but the advertised schemas drop `additionalProperties`, so a wrong argument name passes. No check runs a next step on the compact catalog or a command-line step other than a usage correction.
- Keep the catalog under its byte limit; Never raise a size, line or catalog limit to fit the fix; split code instead.

## Proof

- Proof: Each new check fails on a planted wrong step in a throwaway job, and passes on main's recorded cases.

## Starts from

- Starts from: `crates/biomcp/tests/runner/typed_followups.rs`, `typed_replay.rs`, `word_next.rs`.

## Keeps

- Keeps: Catalog size limit.

## Defers

- Defers: nothing.

## Changes

- Changes: `crates/biomcp/tests/runner/`, typed schemas.
