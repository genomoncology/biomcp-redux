# 1489 — BioMCP's own fields in the closing lists carry reasons in the wrapper list

Status: OPEN.

## Outcome

The 120 entries classed (a) in `sdlc/records/2026-12-12-closing-classification.md`, plus the mis-flagged `ArticleResolution.Resolved.card`, leave the pending lists and appear in `wrappers.txt` as `Type.field | REASON` lines. Each reason says what BioMCP adds: a request echo, paging, a count, a position or offset, its own declaration or help text, a read state, or an envelope or problem field. The lines that remain are split into one pending list per closing ticket (C2 to C5, as the record assigns them), with `PENDING` numbers placed so that each of those tickets edits only its own lines. The four can then land in one batch without a merge conflict.

## Why

The guard's own instruction for a field BioMCP adds: "if BioMCP adds it, add the line `{exception} | REASON` to wrappers.txt". Families A, C, D, F, G, J, K, L and M did this for their own lines. The release needs zero pending entries.

## Starts from

The record's per-entry lines and reasons, and existing `wrappers.txt` reasons for the same kind of field. The ratchet in `crates/biomcp/tests/ratchets/content_types.rs` requires each list's `max:` to equal its line count and never to rise.

## Keeps

No code or reply change. A line moves only when the field holds only what BioMCP adds; never write `seeded` as a field line's reason. The four lines where this disagrees with 1462 are explained in the report.

## Proof

The content-type ratchet; the ratchets stage (1483 maps a list-only change there); the fast check.
