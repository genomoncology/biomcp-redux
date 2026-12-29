# 1710 — The nightly check doesn't blame BioMCP for a busy source

Status: COMPLETE.
Landed: f3dac54da2ba03bc1b400755c4a96b6ec793f2e4

Milestone: 1.0.4

## Outcome

The nightly check of the same question asked several ways doesn't fail a group when a source refused or failed on a way that the group lists as refused. It says "disagree" only about BioMCP.

## Why

On December 29, 2026, one of 399 groups failed: `variant assertions rs6025 --source clinvar`. BioMCP normally asks for one ClinVar ID there, because rs6025 names several alleles. ClinVar limited the request, and BioMCP said so: `failed`, `rate-limited`. The check read that as an answer to a question that must be refused. Asked again, 1.0.3 and the new build give the same refusal with the same ready call.

## Change

In `judge` (`scripts/same_question_compare.py`) a way listed as refused may be unsettled when its reply says that a source failed, as a way listed as absent already may. The list itself stays: rs6025 still names several alleles.

## Proof

- The reply of that night doesn't fail its group; the other two ways agree on 48. Red before.
- That night's whole log, judged again: 0 of 399 groups fail.
- A way listed as refused that answers with records still fails the group, also as a partial reply beside a failed source. Only a reply that failed as a whole is excused (a point of the outside look).
