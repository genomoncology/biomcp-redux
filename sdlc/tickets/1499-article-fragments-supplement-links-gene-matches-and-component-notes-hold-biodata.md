# 1499 — Article fragments, supplement links, gene matches and component notes hold BioData values

Status: OPEN.

## Outcome

Ticket D3 in core's `sdlc/records/2026-12-12-allowed-name-audit.md` (section 4) is done. Each field it lists holds the BioData value the BioData audit batch adds, so it no longer passes the content-type guard by its name alone. Reply JSON is unchanged.

## Why

Publisher text lives in BioData, and no field holds it under an allowed name. Ian, 2026-12-09: "There's no ancillary one-off data models that are not part of the biodata model ecosystem."

## Starts from

The record's D3 entry (fields, BioData additions, touches, order) and its PM decisions. Branch after the closing ticket that owns your files has landed, as the entry's "Order" line says.

## Keeps

Reply JSON field names and values; every case expectation; no check, limit or allow list loosened; an unknown publisher value is kept as text.

## Proof

The ratchets; `make schema-generate` with no diff; the cases of each touched family; the fast check.
