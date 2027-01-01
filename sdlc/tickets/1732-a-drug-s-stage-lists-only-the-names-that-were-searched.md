# 1732 — A drug's stage lists only the names that were searched

Status: OPEN.

Milestone: 1.1
Reader: yes, because a name shown as searched that wasn't makes a zero look proved.

## Outcome

In a row of `search trial --drug-stages`, `names_searched` holds only names that were searched.

## Problem

When ClinicalTrials.gov refuses a request for one drug with all its names, `run_group` in `ctgov/stages/mod.rs` asks again with the caller's names alone. The row still lists NCI's names under `names_searched`, and nothing says that trials naming only those are missing. The statement is false, and the reply can be `complete`.

A caller's own name that the registry can't take ends worse. `sotorasib|` followed by an alias of 13 words gives `failed` with the reason `rejected`, though a search for sotorasib alone works, and the reply doesn't say which name was the trouble. NCI's names pass `name_fits` before they are sent; the caller's don't.

## Change

- The row lists what was sent. After a second request with fewer names it says that the registry refused the others, and the reply isn't `complete`.
- A caller's name that `name_fits` refuses is refused before any request, with that name and the corrected call without it. When it is the only name of its drug, there is no corrected call.

## Proof

- A whole source: every drug with more than one name in the recorded name list, with the name sources answering and refusing in turn: each name shown was sent.
- A recorded or served refusal of the full names: the row's names are the caller's, the reply says what is missing.
- The example above names the alias and offers the call for `sotorasib`, which answers.
- Every existing drug-stages case unchanged.
