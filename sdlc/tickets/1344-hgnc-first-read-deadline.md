# 1344 — hgnc-first-read-deadline

Status: OPEN.

Milestone: 10

## Outcome

The first read of the full HGNC bundle finishes on a live run, or stops with a reply that names the cause and a step that works; its cause is named first.

## Why

Found while building and reviewing 1288 (2026-12-01): the live first read of the full HGNC file ran out of time, so 1288's HGNC case had to use a trimmed recording. A user's first gene search that needs HGNC would hit the same deadline. Under the F16 and F20 rulings: name the cause first (download size, parse cost, or the deadline itself); a sync time limit is a configurable default; scale a budget only for machine load.

## Proof

- Proof: the named cause, with the job log that shows it; a live first read of the full HGNC bundle that completes, or a reply that states the cause and offers a working step (for example `sync hgnc`); a test that fails on the old code if the fix is in the product.

## Starts from

- Starts from: 1288's job logs (j51471, the trimmed-recording README under the HGNC replay), the HGNC bundle declaration and first-read path, ticket 1323's sync code.

## Keeps

- Keeps: every limit unless the cause is shown to be the limit itself, in which case it becomes a named configurable default.
