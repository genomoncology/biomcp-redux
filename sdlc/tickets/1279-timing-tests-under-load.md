# 1279 — timing-tests-under-load

Status: OPEN.

Milestone: 10

## Outcome

`drug-name-search/slow-lookup-stays-complete-at-once` and `mcp-http/framing-resource-deadlines-and-shutdown` pass or fail only on the behaviour they test, under gate load on the M5 and Blue, so an unrelated gate never fails on them.

## Why

Finding F20 of the [quality and test review](../records/2026-11-29-quality-and-test-review.md): two timing tests fail under load.

## Evidence

- `slow-lookup-stays-complete-at-once` starts 25 processes at once, each with a two-second budget, and runs in every landing gate: 11 of 80 failed at 2x load on the build machine, 5 of 6 on a slower loaded machine (j50303, j50376, j50299).
- `framing-resource-deadlines-and-shutdown` failed 1 of 6 under load and has failed in four tickets' worth of history: run a root cause analysis (`skills/rca.md`) and record it in this ticket.
- PM decision (2026-11-30, owner ruling relayed by the coordinator): scale the timing budget as ticket 1250 did. Ticket 1250's rule holds: name the cause and fix it; do not skip, retry or loosen the test, and do not widen a timeout to hide the cause. A budget that scales with what the test itself starts is allowed only where the cause shows the fixed budget measured machine load, not product behaviour. If the cause is a product delay, fix the product (owner ruling, 2026-11-30).

## Proof

- Proof: Each test passes in a loop of repeated runs alongside the rest of its test binary under load on the M5 through `pm job`, with the loop count and job reported; the root cause of the framing failure is named with its evidence.

## Starts from

- Starts from: The two tests and ticket 1250's change in `crates/biomcp-query/tests/article_search.rs`.

## Keeps

- Keeps: What each test asserts about product behaviour.

## Defers

- Defers: Nothing.

## Changes

- Changes: the two tests' files.
