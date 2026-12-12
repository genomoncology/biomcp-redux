# 1487 — Family M's regulatory sources get their public conversions

Status: OPEN.

# Family M's regulatory sources get their public conversions

Status: OPEN.

## Outcome

Each of family M's remaining regulatory sources has a public conversion function that turns the source's raw reply or downloaded file into its BioData records without the fetch layer, with an arm in `biodata-convert-example` and a test against a saved reply we may republish or a synthetic one: Purple Book (`purple_book`), drug recalls (`fda_drug_recall`), safety communications (`fda_dsc`), safety signals (`fda_signals`), withdrawn accelerated approvals (`fda_withdrawals`) and WHO prequalification (`who_pq`).

## Why

The BioData move decision (`sdlc/decisions/2026-12-09-finish-the-biodata-move-for-1-0.md`) says each family adds one conversion per source. Ticket 1477 gave family L's drug sources (and Drugs@FDA and the WHO eEML) their conversions and split these out so each change stays reviewable: these sources are read with the fetch feature and are assembled across several reads (safety communications with their pages, Purple Book products from presentations, signals from an index and quarterly tables).

## Starts from

- Ticket 1477's conversions (`chembl::to_drug`, `drugsfda::to_approvals`, `ema::to_authorizations`, `ddinter::to_interactions` and the others), their no-fetch `#[path]` modules in the adapters' `lib.rs`, and `tests/drug_replies.rs` in `biodata-convert-example`.
- `crate::openfda::rows` for the openFDA recall reply; `biomcp_decode::table` for the file-based sources.
- Orange Book is not a separate source: Drugs@FDA's `reference_drug` product field carries it, and 1477's Drugs@FDA conversion keeps it.

## Keeps

- Reply JSON; every source pace, deadline and licence filter; builds with and without the fetch feature. Never use OncoKB or COSMIC data in fixtures. A value a publisher adds later is kept, never refused or dropped.

## Proof

- One conversion per listed source, each with an example arm and a test against a saved reply; the no-fetch build and lint; the conversion example tests; the fast check; the docs check.
