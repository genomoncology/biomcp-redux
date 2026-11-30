# 1304 — shared-date-parsing

Status: OPEN.

Milestone: 10

## Outcome

Month names and `MM/DD/YYYY` dates are parsed by one shared function with one set of year and digit rules.

## Why

Finding F24 (duplicated mapping) of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md).

## Evidence

- Month names are parsed four times and `MM/DD/YYYY` three times, with different year and digit rules.

## Proof

- Proof: A unit test of the shared parser over every form the copies accepted; existing cases pass; the copies are gone.

## Starts from

- Starts from: find the copies with grep for month-name tables and date patterns.

## Keeps

- Keeps: Dates each source returns today.

## Defers

- Defers: nothing.

## Changes

- Changes: the date-parsing call sites.
