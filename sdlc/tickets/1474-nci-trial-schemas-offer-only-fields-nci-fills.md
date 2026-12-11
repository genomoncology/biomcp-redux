# 1474 — NCI trial schemas offer only fields NCI fills

Status: OPEN.

## Outcome

NCI trial replies' schemas and help list only fields NCI fills. Sponsor, start, primary completion, completion, study type, updated and update qualifier are either filled from NCI's reply or no longer offered for NCI rows.

## Why

Review of 1460 (2026-12-11): on main, NCI's schemas already list those seven fields though NCI never fills them on any command. Help and schemas must not offer unfilled fields (wave 1 lesson 7).

## Starts from

- Starts from: the NCI schema hook from 1460 that hides ClinicalTrials.gov-only fields; NCI's saved replies under tests/replies for which of the seven NCI actually carries; `help search trial` and `help get trial`.

## Keeps

- Keeps: every field NCI does fill; ClinicalTrials.gov rows unchanged; reply values unchanged.

## Proof

- Proof: for each of the seven, either a case showing it filled from a saved NCI reply or the NCI schema and help no longer listing it; regenerated schemas and site pages; the fast check.
