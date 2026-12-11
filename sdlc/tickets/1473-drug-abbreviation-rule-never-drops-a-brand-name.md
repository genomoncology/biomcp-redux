# 1473 — Drug abbreviation rule never drops a brand name

Status: OPEN.

## Outcome

The drug abbreviation rule from ticket 1465 never mistakes a brand name for an abbreviation, catches mixed-case abbreviations such as "CsA", and has unit tests for its unmeasured and wrong-drug branches.

## Why

Review of 1465 (accepted at c5cb70f61): all-caps four-letter brand names such as "ZIAC" are dropped and labelled "unmeasured abbreviation", though a source marks them as brands; mixed-case abbreviations escape the rule; two branches have no unit test. A possible improvement the reviewer measured: sending short abbreviations as `[tiab]` would keep CCNU (0.60 in titles and abstracts) without author-address noise.

## Starts from

- Starts from: `crates/biomcp-query/src/drug/abbreviations.rs` and its table; how each source marks a name's kind (brand, synonym, code); the 1465 review verdict.

## Keeps

- Keeps: the typed, main and official names always sent; the measured table and its 50% cut-off; every drug the 1465 table already decides.

## Proof

- Proof: a case where a drug with an all-caps brand keeps the brand (fails on main); unit tests for the unmeasured and wrong-drug branches; if `[tiab]` is adopted, the table re-measured the same way; the fast check.
