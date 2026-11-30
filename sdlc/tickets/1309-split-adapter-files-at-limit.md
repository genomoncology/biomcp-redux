# 1309 — split-adapter-files-at-limit

Status: OPEN.

Milestone: 10

Depends on: 1264
Depends on: 1283
Depends on: 1292

## Outcome

Adapter files at or within 15 lines of the 300-line limit are split so each has room, and `ctgov/detail.rs` is split so its limit exception is removed.

## Why

Finding F24 (files at their limits) of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md). Never raise a size, line or catalog limit to fit the fix; split code instead.

## Evidence

- Three adapter files sit at exactly 300 lines (`fda_dsc/read.rs`, `clinvar/map.rs`, `civic/variant.rs`); 16 more are within 15 lines, among them `clingen/raw.rs`, `clinvar/search.rs`, `civic/variant_map.rs`. `ctgov/detail.rs` is over its limit by exception.
- Order: land after the tickets that edit these files (1264, 1283, 1292) so splits don't collide.

## Proof

- Proof: The adapter line audit passes with the exception removed and no file within 15 lines of the limit; behaviour unchanged (all cases pass).

## Starts from

- Starts from: the adapter audit config and the named files.

## Keeps

- Keeps: Behaviour.

## Defers

- Defers: nothing.

## Changes

- Changes: the named adapter files, the audit config.
