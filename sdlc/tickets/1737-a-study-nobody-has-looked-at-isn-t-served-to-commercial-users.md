# 1737 — A study nobody has looked at isn't served to commercial users

Status: COMPLETE.
Landed: d87cb043c66b89a45cb2bb04e27b95147d5cd330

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

## Where this stands

Built and reviewed.

cBioPortal's only date field is `importDate`, and a new import moves it: `biliary_tract_msk_2026` read July 30, 2026 before November 6 and reads December 4 now, and 14 TCGA studies of 2018 carry dates after November 6.
So the rule doesn't use the date. BioMCP carries the list of the study IDs read on November 6, and holds back a study that isn't on it.

- The IDs of November 6 weren't kept, only their number, 551, and a checksum. The list is rebuilt, as `docs/cbioportal-study-terms.md` says: today's 556 studies without five new ones. The number fits; the checksum can't be repeated.
- An unknown ID stays `absent`, so a study is held back only once cBioPortal's answer or the catalog shows that it exists. Its replies are read first and then left out.
- The script prints whole descriptions. Picking out the sentences about use would need a rule that reads sentences, and could miss one.
- Proof: `mcp-hosted/use/study-commercial-flags` failed before the change and passes now, with made-up study IDs, because a real one stops being unread once someone reads it. `scripts/test_cbioportal_studies.py` finds the 19 and the five in the recorded catalog of December 8. A live hosted server served 537 studies before and 532 after.
- The five were read on December 31, 2026. None of their descriptions limits the use, so all 556 studies of that day are on the list and restricted use serves 537 again.
