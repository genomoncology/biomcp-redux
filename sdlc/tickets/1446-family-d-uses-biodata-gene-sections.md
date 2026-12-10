# 1446 — Family D uses BioData: gene sections

Status: OPEN.

## Outcome

Every content type of this family (gene sections) is a BioData record: the adapters build BioData values, the local structs are deleted or become wrappers that hold the BioData value, the family's pending list in the content-type ratchet is empty (`max: 0`), and each source in the family has a public conversion function.

## Why

Ian, 2026-12-03: "the whole project was based on the idea of we're building everything on biodata." Ian, 2026-12-09: "There's no ancillary one-off data models that are not part of the biodata model ecosystem." Family D of the [BioData move](../planning/biodata-move.md) ([decision](../decisions/2026-12-09-finish-the-biodata-move-for-1-0.md)).

## Scope

Outcome: ClinGen, GenCC, constraint, expression, OncoKB gene, CIViC gene and withdrawn-gene content are BioData records. BioData half (M): new `gene::annotations`; validity and GenCC records extend `DiseaseAssociation` as the move list says. Core half (M): `response/gene/*.rs`, `response/gene_discovery.rs`, `response/disease_validity.rs` (it embeds the validity and GenCC types); adapters `clingen`, `gencc`, `gnomad` constraint, `hpa`, `oncokb` gene, `civic` gene, `hgnc`. JSON: unchanged. Collides with: C on `crates/biomcp-adapters/src/gnomad/` (different files: `mod.rs` constraint against `variant.rs`); F on nothing if F leaves `disease_validity.rs` to D.

Only the "Core half" of the paragraph above is this ticket; the BioData half is the paired BioData ticket, built by the same developer first.

## Starts from

- Starts from: section 3 of `sdlc/planning/biodata-move.md`, "How every family pair works" (the core half, what always changes, the proof commands, the pin) and the family D paragraph; the family's entries in `sdlc/planning/biodata-move-classification.json`; the family's file under `crates/biomcp/tests/ratchets/content_types/pending/`; ticket 1401's conversion-function pattern in `crates/biodata-convert-example`.

## Keeps

- Keeps: every JSON field name and value in replies and every existing case expectation, except the changes the Scope names; every `biomcp.*` reply schema ID. A moved type registered on its own changes its schema ID from `biomcp.NAME/N` to `biodata.NAME/1`. When a reply changes, its help text, docs pages and saved replies change in this ticket. No check, limit or allow list is loosened, and the ratchet's wrapper list gains an entry only with a kind and a reason.

## Proof

- Proof: the content-type ratchet with this family's pending list at `max: 0`; `make schema-generate` leaves no diff after commit; the family's cases; `cargo run -p biodata-convert-example` for each new function; the fast check through `relay ticket check` (the lander runs the landing gate once per wave). While developing, the branch pins BioData at the paired ticket's branch commit; the lander re-pins core main once per wave.

Depends on: biodata-public/0036
