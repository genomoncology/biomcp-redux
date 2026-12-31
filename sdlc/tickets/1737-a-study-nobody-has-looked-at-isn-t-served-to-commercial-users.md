# 1737 — A study nobody has looked at isn't served to commercial users

Status: OPEN.

Milestone: 1.1

## Outcome

A cBioPortal study that nobody has looked at yet isn't served to commercial users.

## Problem

`cbioportal/commercial.rs` names 19 studies that commercial use may not see, read from their descriptions on November 6, 2026. A restricted study that cBioPortal adds later would be served without a word.

## Change

- The list says when it was read. A study that cBioPortal released or imported after that day is held back for commercial use, with a reply that names the study, says that its terms haven't been checked, and links it. The date comes from cBioPortal's own field for the study.
- A script lists the studies newer than that day with the sentences about use from their descriptions, for a person to read. It decides nothing. It runs before each release and its step stands on the release page.

## Proof

- Today's 19 stay held back; the script finds the same 19 among today's studies and says which are new.
- A recorded study with a later date is held back for commercial use and served otherwise.
- Every study served today is served after, unless it is newer than the list.
