# 1497 — Drug label and FDA communication text hold BioData values

Status: OPEN.

## Outcome

Ticket D1 in core's `sdlc/records/2026-12-12-allowed-name-audit.md` (section 4) is done. Each field it lists holds the BioData value the BioData audit batch adds, so it no longer passes the content-type guard by its name alone. Reply JSON is unchanged.

## Why

Publisher text lives in BioData, and no field holds it under an allowed name. Ian, 2026-12-09: "There's no ancillary one-off data models that are not part of the biodata model ecosystem."

## Starts from

The record's D1 entry (fields, BioData additions, touches, order) and its PM decisions. Branch after the closing ticket that owns your files has landed, as the entry's "Order" line says.

## Keeps

Reply JSON field names and values; every case expectation; no check, limit or allow list loosened; an unknown publisher value is kept as text.

## Proof

The ratchets; `make schema-generate` with no diff; the cases of each touched family; the fast check.

## Report

- Pins BioData `bfb4c3f9ba7177b37c3c34a85959973c92bcccaa` (main, with BioData 0053, 0055 and 0056) in `Cargo.toml`, `Cargo.lock` and `deny.toml`.
- `DrugLabelText.text` and `DrugLabelExcerpt.text` hold `biodata::DrugLabelWording`, which keeps the label's wording exactly as supplied, whitespace and empty text included. `DrugSafetyCommunicationCard.text` holds `biodata::DrugSafetyCommunicationText`, built from the same checked text as before.
- `fda_dsc::SearchRow.text` holds `Option<Option<DrugSafetyCommunicationText>>`: `None` while the page is unread, `Some(None)` when the page was read and shows no visible text. `DrugSafetyCommunicationText` holds checked, nonempty text, so empty page text cannot be a value; the outer `Option` keeps such a page counted as searched, exactly as the empty string was before, so `searched`, `text_searched`, the unread notices and the "Searched the full text of N of M" hint are unchanged. Text that the checked constructor refuses (only text over BioData's length limit, since control characters are escaped) is also kept as read with no text.
- BioData 0056 adds an optional `url` to `SupplementFile`, so the JATS supplements reader, which builds it literally, sets `url: None` (the JATS body names the file, not its address). The two lines match ticket 1498's character for character. The key is omitted when absent, so replies are unchanged.
- New synthetic case `tests/cases/drug/fda-dsc-empty-page.yaml`: a communication whose page has FDA's main block but no visible text is read, matches by title, and counts as searched (45 of 45).
- No `wrappers.txt` line was added or removed: each field now holds a BioData value, so the guard no longer judges it by its name.
- The site's BioData family rules gain `supplement-cell-text`, `supplement-url` (articles) and `document-text` (shared), the three 0056 keys no existing rule places, so the site build accepts the pinned BioData. The lines match ticket 1498's character for character, so the two branches merge cleanly.
