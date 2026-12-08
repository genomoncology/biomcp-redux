# 1420 — one-drug-name-resolver

Status: OPEN.

Milestone: 10

## Outcome

A typed drug name is resolved once, to one record, by one resolver that `get drug` and every search that widens a drug name use (trial, article, adverse event, label, pgx and the rest). Searches widen with that record's names instead of whichever source answered first, so acetaminophen and paracetamol, aspirin and acetylsalicylic acid, and Plavix and clopidogrel reach the same record and the same results. "Several candidates" and "lookup unfinished" become `partial`, with the reason, in one place. There is one salt and ester word list. One shared step drops synonyms that carry a provider's query syntax (review B1, the `#` that breaks PubMed). The search query types carry the resolved drug rather than plain text, so a command cannot send an unchecked name to a source.

## Why

`sdlc/records/2026-12-08-rca-name-resolution.md`: every name bug since 1405 (1405, 1407, 1409, 1412, review B5) is a command resolving names its own way, and each fix so far patched one command. Two salt lists (29 and 17 words) and a third label salt ranking already disagree.

## Proof

- Proof: same-question cases from saved replies for the pairs above and for Plavix in pgx, each failing on main; `get drug ketorolac label` finds the "ketorolac tromethamine" labels once the one list holds "tromethamine" (1414 defers it here); the live same-question sweep (1415) agrees on every drug group it lists; `make landing-gate` passes.

## Starts from

- Starts from: the RCA's file and line evidence; `crates/biomcp-query/src/drug/name_gather.rs`, `drug/name_pages/mychem.rs`, `pgx/search.rs`, and each command's search that widens a drug name. 1409 lands first; its own-name rule moves into the resolver unchanged.

## Keeps

- Keeps: every record `get drug` opens today for the 1409 comparison list, unless the record shows it better.

## Absorbs

- Absorbs: 1412 (pgx brands and synonyms) and the drug part of review B5. 1411 stays separate and lands first; its guard moves into the shared step.

## Defers

- Defers: label ranking that needs a clinical reviewer (1414 holds the factual part).

## Added from the 1410 review

Since 1410, MyChem's all-digit records are readable, and for pembrolizumab, Keytruda, atezolizumab, Tecentriq, durvalumab and dupilumab the top-scored record is now the thin Guide to Pharmacology entry: pembrolizumab's cross-references fall from 24 to 3 (no DrugBank, ChEMBL, RxNorm, UNII or NCI Thesaurus IDs), atezolizumab loses its ATC code, and brand names carry HTML entities (`Keytruda&reg;`). Among MyChem records for the same drug, the resolver merges or prefers the record with the richest identifiers, and names are HTML-decoded. Release-blocking: these six names must show at least main-before-1410's identifiers.
