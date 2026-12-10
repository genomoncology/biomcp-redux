# 1447 — Family E uses BioData: NCI trials, biomarkers and organizations

Status: OPEN.

## Outcome

Every content type of this family (nci trial sections, biomarkers and organizations) is a BioData record: the adapters build BioData values, the local structs are deleted or become wrappers that hold the BioData value, the family's pending list in the content-type ratchet is empty (`max: 0`), and each source in the family has a public conversion function.

## Why

Ian, 2026-12-03: "the whole project was based on the idea of we're building everything on biodata." Ian, 2026-12-09: "There's no ancillary one-off data models that are not part of the biodata model ecosystem." Family E of the [BioData move](../planning/biodata-move.md) ([decision](../decisions/2026-12-09-finish-the-biodata-move-for-1-0.md)).

## Scope

Outcome: no reply field is named in NCI's words and no `Nci*` content struct remains; NCI arms, outcomes and eligibility are BioData's `TrialArm`, `TrialOutcome`, `TrialEligibility`. BioData half (S): extend `trial_detail.rs` with the NCI-only values (disease with lead flag and inclusion indicator, biomarker, structured eligibility numbers, intervention concept, criterion order, matched site), an NCIt concept record for biomarkers, an organization record using `TrialCoordinates`, the NCI phase vocabulary. Core half (M): `response/nci_trial.rs`, `nci_detail.rs`, `nci_phase.rs`, `biomarker.rs`, `organization.rs`; adapter `nci`. JSON changes (decision 1): `nci_thesaurus_concept_id` becomes `ncit_id`, `inclusion_indicator` becomes `inclusion`, `is_lead_disease` becomes `lead`, `org_*` loses its prefix, NCI outcome `name`/`timeframe`/`type_code` become `measure`/`time_frame`/`kind` with the native code kept. This completes 1393's written outcome. Collides with: K on BioData's trial files (E owns `trial_detail.rs`; K adds a new `trial_results.rs`).

Only the "Core half" of the paragraph above is this ticket; the BioData half is the paired BioData ticket, built by the same developer first.

## Starts from

- Starts from: section 3 of `sdlc/planning/biodata-move.md`, "How every family pair works" (the core half, what always changes, the proof commands, the pin) and the family E paragraph; the family's entries in `sdlc/planning/biodata-move-classification.json`; the family's file under `crates/biomcp/tests/ratchets/content_types/pending/`; ticket 1401's conversion-function pattern in `crates/biodata-convert-example`.

## Keeps

- Keeps: every JSON field name and value in replies and every existing case expectation, except the changes the Scope names; every `biomcp.*` reply schema ID. A moved type registered on its own changes its schema ID from `biomcp.NAME/N` to `biodata.NAME/1`. When a reply changes, its help text, docs pages and saved replies change in this ticket. No check, limit or allow list is loosened, and the ratchet's wrapper list gains an entry only with a kind and a reason.

## Proof

- Proof: the content-type ratchet with this family's pending list at `max: 0`; `make schema-generate` leaves no diff after commit; the family's cases; `cargo run -p biodata-convert-example` for each new function; the fast check through `relay ticket check` (the lander runs the landing gate once per wave). While developing, the branch pins BioData at the paired ticket's branch commit; the lander re-pins core main once per wave.

Depends on: biodata-public/0037
