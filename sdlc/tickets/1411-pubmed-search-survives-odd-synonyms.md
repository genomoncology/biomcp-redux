# 1411 — pubmed-search-survives-odd-synonyms

Status: OPEN.

Milestone: 10

## Outcome

`search article --drug hydrocortisone --disease "adrenal insufficiency"` returns the same articles as `--drug Cortef` (about 4,668), not "complete, 0". Names carrying PubMed query syntax (at least `#`; check brackets, colons, asterisks and quotes too) are left out of or safely quoted in the term, and a PubMed reply that carries an error message with a zero count is `failed`, never `complete`. The same check is made for the other sources that take widened drug names in a query (ClinicalTrials.gov, openFDA, Europe PMC).

## Why

Finding B1 of `sdlc/records/2026-12-08-adversarial-review-1-0.md`: a source synonym "Hc #1" is read by PubMed as a reference to an earlier search, and the error is kept as a notice.

## Proof

- Proof: a case from saved replies for the hydrocortisone search that fails before the change, and a live run of both spellings agreeing.

## Starts from

- Starts from: `crates/biomcp-adapters/src/pubmed/query.rs:13`, `pubmed/mod.rs:159`, `pubmed/raw.rs:42`, and finding B1.

## Keeps

- Keeps: article search totals for names without odd characters, and honest notices for real PubMed warnings.

## Defers

- Defers: nothing.

## Changes

- Changes: the PubMed adapter, the shared place drug names are put into source queries, cases.
