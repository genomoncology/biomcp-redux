# 1682 — A call with one possible meaning is answered

Status: OPEN.

Milestone: 1.1; its first reading, the missing or misplaced action, also for 1.0.4

## Outcome

Where a tool call can mean only one thing, BioMCP does it and says in the answer how it read the call. Where it can mean two things, it refuses as today, with a corrected call that is ready to send.

## Why

In 54 refused calls that agents made in our own chats in December 2026, the largest group, 19, left out `action` or put it in the wrong place: `{"search": {"condition": "melanoma"}}`. The call names `search`, and nothing else is possible. An agent usually recovers, but the person waits, and some agents give up.

## Change

These are readings of the call before it is checked, in the typed tools (`crates/biomcp/src/mcp/typed`). One owner holds them, as data where it can.

- **The action.** Missing, with exactly one action's object given: that action. The same for `{"action": {"search": {…}}}`. Options beside the action instead of inside its object: move them in. No action and no object: the action whose options hold every name given, if there is exactly one.
- **The option's name.** A second name for the same thing, per action: `drug` for `intervention` in a trial search; `symbol` for `id` in `gene get`; `sections` for `section`; the plural of a name that takes a list, such as `conditions`. For the protein actions, `id` for `accession` and for `isoform`, and `gene` when it leads to exactly one reviewed human accession. If both names are given with different values: refuse.
- **The value.** `Phase 3` and `Phase III` as `3`. Two statuses in one trial search as either of them, if the source can ask it in one search; the total must count both. `state` and `city` in a trial search only if ClinicalTrials.gov can filter by them in the same request; if it can't, they stay refused, and the ticket's record says so.
- **A source or section that only one choice fits.** `disease get` with `section: genes` reads Monarch without `source`, because no other source has that section. `drug get` with `section: targets` has two sources, so it stays a refusal.
- **What the answer says.** One notice with the call as it was read, in the form that would have been right. A call that needed no reading carries none.

## Not in this ticket

The command line. Guessing at misspellings. Any value that would change what is searched, such as `open` for a status: it could mean recruiting, or recruiting and not yet recruiting. New options.

## Proof

- Each reading has a case that is red before the change: the call as an agent wrote it gives the same `result` as the right call, plus the notice.
- For each reading, a neighbour with two meanings is still refused, and the call in its `next` works as it stands.
- The 54 refused calls, replayed: how many now work, how many are still refused and why, and none of them answers another question than the one asked. A second reader checks that last point.
- A right call's reply is byte for byte what it was.
- The tool definitions don't grow by more than 1 percent.
