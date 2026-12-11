# 1477 — Drug sources get their public conversions

Status: OPEN.

## Outcome

Each drug source has a public conversion function that turns the source's raw reply into BioData records without the fetch layer, with an arm in `biodata-convert-example` and a test against a saved reply we may republish or a synthetic one: family L's ChEMBL, MyChem, openFDA label, Drugs@FDA, EMA, WHO eEML, DDInter and Open Targets, and family M's regulatory sources once ticket 1462 lands.

## Why

The BioData move decision (`sdlc/decisions/2026-12-09-finish-the-biodata-move-for-1-0.md`) says each family adds one conversion per source. Families L and M deferred theirs (question 867), ticket 1452 was widened to take them, and its developer and PM split them out here (question 1272) because they need their own module splits and design choice.

## Starts from

- The gene-section conversions of 1452 (`gnomad::to_constraint`, `clingen::to_validity`, `gencc::to_submissions` and the others), their no-fetch `#[path]` modules in the adapters' `lib.rs`, and the shared table reader `biomcp_decode::table`.
- Each drug module is fetch-only, and its mapping reads fetch-only helpers in `drug_sources` (name kinds, received dates, publisher terms). Those helpers that hold no fetch policy move out first, so a mapping can build without fetch.
- MyChem's card mapping keeps only the components the leg's licence policy allows (`drug_sources::components`). The conversion must keep that filter in force: it applies the same default component policy without a leg, never passing through a component BioMCP would leave out.

## Design choice

A drug card has no single BioData record: it is a `DrugIdentity`, its `DrugRecordDetails` and four `DrugIdentityRelation` lists (cross-references, parents, products, formulations). Either BioData gains a `DrugRecord` aggregate holding them, or each source gets one conversion per existing record. Recommended: the `DrugRecord` aggregate, built from the same mapped card BioMCP replies with, because a card's parts only make sense together (the relations name the identity they hang from) and one call per source keeps the example and tests to one arm each. Sources whose reply is not a card (Drugs@FDA approvals, EMA and WHO listings, DDInter interactions, Open Targets indications and targets) convert to their existing records.

## Keeps

- Reply JSON; every source pace, deadline and licence filter; builds with and without the fetch feature. Never use OncoKB or COSMIC data in fixtures.

## Proof

- One conversion per listed source, each with an example arm and a test against a saved reply; the no-fetch build and lint; the conversion example tests; the fast check; the docs check.
