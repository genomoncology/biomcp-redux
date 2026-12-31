# 1751 — A city written with its state finds its trials

Status: OPEN.

Milestone: 1.0.5
Reader: yes, because a patient's trials read as none.

Worth: A, wrong in the released version; agents write places this way.
Files: how a trial search reads a place (1682), cases. On main and on the 1.0 line.

## Outcome

A trial search for a city written with its state finds the trials there, and a place that can't be a city never ends as "0, complete".

## Problem

Read on December 31, 2026, in 1.0.4 and on biomcp.org: `{"search":{"condition":"melanoma","city":"Boston MA"}}` answers 0, `complete`; `Boston` gives 399. `Houston TX` fails even with `state: TX` beside it. `Texas` and the text `"null"` as the city give 0.

## Change

- A city followed by a US state, by name or its two letters, with a comma or without, is read as that city in that state, by the state list the search already has. `read_as` says so. A state given beside it must agree; if it doesn't, the call is refused with both readings.
- A US state given as the city is searched as the state, unless the registry has a city of that name (New York, Washington): then both are offered.
- The text "null" counts as nothing given.
- A place search that finds nothing is `partial` when the same search without the place finds trials, and says how many.

## Proof

- The rows above, recorded: red before the change.
- A whole source: every US city with trial sites in 500 trials of the registry, written "City ST", "City, ST" and "City, State": the same trials as the city with its state given apart.
- Cities whose own name ends like a state's letters or name (Kansas City, Oklahoma City, New York) and cities outside the US stay as they are.
