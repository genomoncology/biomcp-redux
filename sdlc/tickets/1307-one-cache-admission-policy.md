# 1307 — one-cache-admission-policy

Status: OPEN.

Milestone: 10

Depends on: 1280

## Outcome

The cache admission test is defined once with one policy.

## Why

Finding F24 (duplicated mapping) of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md).

## Evidence

- A cache admission test is written in 11 places with two policies. Pick the policy the docs state and record it in the ticket.

## Proof

- Proof: A unit test of the shared admission function; existing cases pass; the copies are gone.

## Starts from

- Starts from: find the copies with grep in `crates/biomcp-fetch/` and the adapters.

## Keeps

- Keeps: Cached data stays valid.

## Defers

- Defers: nothing.

## Changes

- Changes: cache admission call sites.
