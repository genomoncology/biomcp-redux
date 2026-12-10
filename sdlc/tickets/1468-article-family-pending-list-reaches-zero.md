# 1468 — Article family pending list reaches zero

Status: OPEN.

## Outcome

Family N's pending list is empty: the 32 publisher-value article fields that BioMCP still holds come from BioData records, and `wrappers.txt` holds only fields BioMCP computes.

## Why

Family N's first move (ticket 1463) set the pending list's ceiling to 32 so the debt stays counted; the 1.0 release needs zero allow-list entries.

## Starts from

- Starts from: 1463's handoff list of the 32; the BioData pair ticket's records; the family's ratchet ceiling.

## Keeps

- Keeps: every reply's values and article IDs; fetch and next-step IDs identical; reply schema bumps only where a shape changes.

## Proof

- Proof: the pending ceiling at 0; reply schemas regenerated; `make site-build`; the fast check.
