# 1287 — article-sources-nothing-and-scope

Status: OPEN.

Milestone: 10

Depends on: 1282

## Outcome

Each of these sources' own "nothing" and "not this one" answers is mapped on purpose: an empty answer reads `complete` with zero or `absent`, an out-of-scope record reads as a scope refusal that names the scope, on every route to the source, and none offers a retry that cannot succeed. Sources: Semantic Scholar, PubTator, PMC Open Access.

## Why

Finding F18 (and the matching rubric grades for steps 3, 4 and 6) of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md): the source said "nothing" or "not this one", and BioMCP says it failed.

## Evidence

- Semantic Scholar: `article references 10.1038/nature05933 --source semantic-scholar` is `failed` `unavailable`; the publisher elided the references. `article pdf 10.64898/2026.01.22.701073 --save x.pdf` disagrees with `get article 10.64898/2026.01.22.701073`.
- PubTator: `search article --source pubtator --gene NOTAGENEXYZ`; `get article 43102389 --section annotations`.
- PMC Open Access: `article text 38376333`; `article text 40073356` against `get article 40073356 --section fulltext` disagree.
- Depends on ticket 1282 for the no-retry rule; this ticket maps the reasons. A scope fix covers every route to the source (design step 10).

## Proof

- Proof: Outside-in cases on recorded replies, one per witness above, each showing the mapped outcome; each fails on main.

## Starts from

- Starts from: the article routes in `crates/biomcp-query/src/article/` and their adapters.

## Keeps

- Keeps: Real outages still read `failed` with their reason.

## Defers

- Defers: nothing.

## Changes

- Changes: `crates/biomcp-adapters/src/{semantic_scholar,pubtator,pmc_oa}/`, article cases.
