# 1442 — Drug name lookup reads each MyChem record once

Status: OPEN.

## Outcome

A drug name lookup reads each MyChem record or query at most once, so a lookup that a single caller makes alone (Pepaxto is the known case) finishes inside the name-lookup window and is no longer partial for lack of time, without changing MyChem's pace or the window.

## Why

Ticket 1436 found that MyChem is paced at one read per second per server (BioThings' guidance for large queries) and a name lookup gets about 8 seconds, so a lookup needing more than about eight reads comes back partial even with no other load. Pepaxto's lookup makes 10 reads, two of them repeats of reads it already made. The pace follows the provider's guidance and stays; the window stays. Fewer reads is the fix within our control, and it also shortens every lookup under parallel load.

## Starts from

- Starts from: the 1436 findings in `sdlc/tickets/1436-*.md`; the drug name resolver under `crates/biomcp-query/src/drug/resolve/` and the MyChem calls it makes; how `search_names.rs` records each read. Record, for the 71-brand table in `sdlc/records/1420/`, how many MyChem reads each lookup makes on main and how many are repeats.

## Keeps

- Keeps: MyChem's one-read-per-second pace, the name-lookup deadline, every reply's facts and statuses for names that finish today, and the one-row-per-source reply shape from 1436.

## Proof

- Proof: the read counts before and after for the 71-brand table, recorded in this ticket file; a saved-reply case where Pepaxto alone is complete (or, if MyChem truly needs more than eight distinct reads, an honest partial with the read list, and the ticket says so); the fast check; the docs check.
