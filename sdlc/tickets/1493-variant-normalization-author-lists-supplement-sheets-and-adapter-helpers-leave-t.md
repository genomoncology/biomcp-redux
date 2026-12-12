# 1493 — Variant normalization, author lists, supplement sheets and adapter helpers leave the closing list

Status: OPEN.

## Outcome

Ticket C5 in core's `sdlc/records/2026-12-12-closing-classification.md` is done: every line that record assigns to C5 has left its pending list, and the pending list for C5 is empty. Each field holds the BioData value or record the record names, flattened so reply JSON is unchanged except where the record names a change. Reply schema majors rise only where `make schema-release-check` says so.

## Why

The 1.0 release has no one-off data models outside BioData (Ian, 2026-12-09: "There's no ancillary one-off data models that are not part of the biodata model ecosystem"), and the content-type guard must reach zero pending entries.

## Starts from

The record's C5 section (Outcome, Starts from, Touches) and its per-entry lines, and the PM decisions at its top. The BioData values come from the BioData closing ticket, which lands first; pin its tip while developing.

## Keeps

Every reply's JSON field names and values, except where the record names a change. Every existing case expectation. No check, limit or allow list loosened. A publisher value BioMCP doesn't recognise is kept as text. A `wrappers.txt` line only with its own reason.

## Proof

The content-type ratchet with this ticket's list at 0. `make schema-generate` leaves no diff. The cases of each touched family. The fast check.
