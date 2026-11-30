# 1299 — article-grant-author-limits-stated

Status: OPEN.

Milestone: 10

Depends on: 1270

## Outcome

Article, grant and author replies state their fixed limits: LitSense's top-100 cap (with `truncated` true when it applies), grants that are not NIH-funded, that `get article` resolves DOIs through PubMed and Europe PMC, LitVar's search limit, ORCID's record limits; PubMed search rows keep season and month-range dates as `get` does.

## Why

Findings F22 and F25 (PubMed dates) and the step 5 and 8 grades of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md).

## Evidence

- `search article --source litsense --gene NF2` reports the top-100 cap as a total with `truncated: false`.
- Grants are described as NIH-funded though 4.6% are other agencies'.
- PubMed DOI resolution is stated nowhere (ticket 1270 adds Europe PMC; state the result).
- `search article --source litvar --variant V600E`; `get author 0000-0002-1825-0097` (limits not stated).
- PubMed season and month-range dates are dropped from search rows and kept by `get` (PMID 2081192).

## Proof

- Proof: Outside-in cases on recorded replies for each item.

## Starts from

- Starts from: the article, grant and author routes and their adapters.

## Keeps

- Keeps: Results themselves.

## Defers

- Defers: nothing.

## Changes

- Changes: article, grant and author adapters, matching cases.
