# 1419 — help-examples-use-saved-replies

Status: OPEN.

Milestone: 10

## Outcome

`make docs-check` passes when an outside source is down. The published help examples (`schema-discovery/help-examples`, added on the docs branch) replay saved replies in docs-check, the same way other cases do, so an outage at VariantValidator, the EBI Complex Portal or any other source cannot fail it. The same examples still run live in the nightly live check, where an outage is reported against the source rather than blocking a landing. A case whose saved reply is missing fails with a message naming the example, and a documented command refreshes the saved replies.

## Why

Docs-check failed twice on the same docs head (Complex Portal 503, then VariantValidator 503) while nothing in the change was wrong. A gate that fails on someone else's outage blocks landings and teaches people to rerun until it passes.

## Proof

- Proof: docs-check passes on the docs branch with the network off for the help examples; a removed saved reply fails naming its example; the nightly live check runs the examples live.

## Starts from

- Starts from: the help-examples case and its runner on `ticket/0401-refresh-docs-site`, the existing saved-reply cases under `tests/cases/` and `tests/replies/`, and `scripts/nightly_live_check.py`.

## Keeps

- Keeps: every published example and its expected output; the live check of them, moved to nightly.

## Changes

- Changes: the help-examples case runner, its saved replies, `scripts/nightly_live_check.py`, and the Makefile only if needed.
