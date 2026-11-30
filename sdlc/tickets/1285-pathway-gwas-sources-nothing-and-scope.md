# 1285 — pathway-gwas-sources-nothing-and-scope

Status: OPEN.

Milestone: 10

Depends on: 1282

## Outcome

Each of these sources' own "nothing" and "not this one" answers is mapped on purpose: an empty answer reads `complete` with zero or `absent`, an out-of-scope record reads as a scope refusal that names the scope, on every route to the source, and none offers a retry that cannot succeed. Sources: Reactome, WikiPathways, GWAS Catalog.

## Why

Finding F18 (and the matching rubric grades for steps 3, 4 and 6) of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md): the source said "nothing" or "not this one", and BioMCP says it failed.

## Evidence

- Reactome: `search pathway --gene NOTAGENEXYZ` is `failed`, exit 4; the gene is unknown.
- WikiPathways: `pathway events WP100`; a mouse pathway ID is `absent` in WikiPathways and a usage refusal in Reactome: make them agree (F21).
- GWAS Catalog: `search gwas --trait-id mondo_0004989` is `failed` `bad-reply`; the source holds 2,094 rows under the upper-case ID (ticket 1219 fixed `--trait` only). `get gwas association:15710339` states no limit (step 8).
- Depends on ticket 1282 for the no-retry rule; this ticket maps the reasons. A scope fix covers every route to the source (design step 10).

## Proof

- Proof: Outside-in cases on recorded replies, one per witness above, each showing the mapped outcome; each fails on main.

## Starts from

- Starts from: the pathway and GWAS routes and their adapters.

## Keeps

- Keeps: Real outages still read `failed` with their reason.

## Defers

- Defers: nothing.

## Changes

- Changes: `crates/biomcp-adapters/src/{reactome,wikipathways,gwas}/`, pathway and gwas cases.
