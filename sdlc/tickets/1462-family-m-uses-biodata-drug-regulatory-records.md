# 1462 — Family M uses BioData: drug regulatory records

Status: OPEN.

## Outcome

Every content type of this family (drug regulatory records) is a BioData record: the adapters build BioData values, the local structs are deleted or become wrappers that hold the BioData value, the family's pending list in the content-type ratchet is empty (`max: 0`), and each source in the family has a public conversion function.

## Why

Ian, 2026-12-03: "the whole project was based on the idea of we're building everything on biodata." Ian, 2026-12-09: "There's no ancillary one-off data models that are not part of the biodata model ecosystem." Family M of the [BioData move](../planning/biodata-move.md) ([decision](../decisions/2026-12-09-finish-the-biodata-move-for-1-0.md)).

## Scope

Drugs@FDA products and submissions, Purple Book, drug recalls, safety communications, safety signals, withdrawals, WHO prequalification and essential medicines (21 types). BioData half (M): `drug::regulatory` gains them; `DrugFdaSubmission` extends `AuthorizationEvent`. Core half (M): `drug/fda.rs`, `purple_book*.rs`, `recall.rs`, `dsc.rs`, `safety_signal.rs`, `withdrawal.rs`, `who.rs`, `eml.rs`; adapters `drugsfda`, `purple_book`, `fda_drug_recall`, `fda_dsc`, `fda_signals`, `fda_withdrawals.rs`, `who_pq`, `who_eml`. JSON: unchanged. Depends on: L-c for the shared files.

Only the "Core half" of the paragraph above is this ticket; the BioData half is the paired BioData ticket, built by the same developer first.

## Starts from

- Starts from: section 3 of `sdlc/planning/biodata-move.md`, "How every family pair works" (the core half, what always changes, the proof commands, the pin) and the family M paragraph; the family's entries in `sdlc/planning/biodata-move-classification.json`; the family's file under `crates/biomcp/tests/ratchets/content_types/pending/`; ticket 1401's conversion-function pattern in `crates/biodata-convert-example`.

## Keeps

- Keeps: every JSON field name and value in replies and every existing case expectation, except the changes the Scope names; every `biomcp.*` reply schema ID. A moved type registered on its own changes its schema ID from `biomcp.NAME/N` to `biodata.NAME/1`. When a reply changes, its help text, docs pages and saved replies change in this ticket. No check, limit or allow list is loosened, and the ratchet's wrapper list gains an entry only with a kind and a reason.

## Proof

- Proof: the content-type ratchet with this family's pending list at `max: 0`; `make schema-generate` leaves no diff after commit; the family's cases; `cargo run -p biodata-convert-example` for each new function; the fast check through `relay ticket check` (the lander runs the landing gate). While developing, the branch pins BioData at the paired ticket's branch commit; the lander re-pins core main once per wave.

Depends on: biodata-public/0045
