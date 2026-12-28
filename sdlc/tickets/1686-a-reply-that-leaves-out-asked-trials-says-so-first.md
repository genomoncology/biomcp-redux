# 1686 — A reply that leaves out asked trials says so first

Status: OPEN.

Milestone: 1.1; the word "partial" and the line that says what is left, also for 1.0.4

## Outcome

When somebody asks for 20 trials by ID and one reply holds six, the reply says so first, in words an agent can't overlook, and gives the call for the rest.

## Why

`trial get` with 20 IDs and `section: arms` returns six cards and `"status": "complete"`. The rest is named in `page` (`"returned": 6, "total": 20, "truncated": true`) and in `next`, so nothing is lost. But a careful agent read "complete", took the six for all, and made a report from it on December 28, 2026.

## Change

- A read by ID that leaves out a named ID for lack of room is `partial`, with `incomplete` naming the reason and the IDs still to ask. The `next` call stays as it is.
- The first notice says it in one line: "6 of 20 trials are in this reply; 14 are left. Send the call in next."
- All reads that take several IDs: trials, genes, drugs, proteins, articles. List them in this ticket.
- A search page stays `complete`: it was asked for a page.
- A card in a batch says which parts it left out. Today conditions and interventions are missing without a word. If they fit in a short form, as in a search row, they are in the card.
- The help and the examples show the short way for many trials: a search with `fields`, up to 100 rows in one call.

## Not in this ticket

Larger replies. A second call made by itself.

## Proof

- The 20 trials: red before the change. Following `next` until it ends gives each of the 20 once.
- One ID that doesn't exist among 20: named as not found, not as left out.
- A batch that fits is byte for byte what it was, apart from the parts named above.
- Each command in the list has a case.
