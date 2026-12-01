# 1294 — myvariant-assembly-get-and-search

Status: OPEN.

Milestone: 10

Depends on: 1274

## Outcome

`get variant` and `search variant` on MyVariant.info use the same default assembly, or each reply states the assembly it used in its `query`; a search with no `--build` never silently reads a different index from the get that offered it.

## Why

Finding F21 (MyVariant.info) and the step 2, 5 and 6 grades of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md).

## Evidence

- `get variant` defaults to GRCh38 and `search variant` to the source's hg19 index, stated nowhere. `search variant --source myvariant --query '_exists_:snpedia'` returns hg19 rows with no build in `query`.
- Ticket 1274 makes next steps carry the build; this ticket settles the default and states it.

## Assembly choice

MyVariant search sends and echoes GRCh38 by default, matching variant get. Ticket [0107](0107-variant-search-build-default.md) still governs region validation and returned coordinates. Regions require an explicit build, and candidate coordinates need their own source evidence. A search for fields available on the older index can use `--build GRCh37`. Ticket [1274](1274-variant-step-carries-build.md) still governs record-specific follow-ups.

## Proof

- Proof: Outside-in cases on recorded replies: a search with no `--build` states its assembly; get and search agree on the default.

## Starts from

- Starts from: `crates/biomcp-types/src/query/variant_search.rs` and the MyVariant adapter.

## Keeps

- Keeps: Explicit `--build` calls.

## Defers

- Defers: nothing.

## Changes

- Changes: `crates/biomcp-types/src/query/variant_search.rs`, `crates/biomcp-adapters/src/myvariant/`, variant cases.
