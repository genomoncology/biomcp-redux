# 1465 — Drug search never sends an abbreviation that mostly means something else

Status: OPEN.

## Outcome

A drug search never sends a short capital abbreviation that PubMed or another source reads mostly as something else. `search article abacavir` does not search "ABC" (81,956 PubMed articles against 2,933 for abacavir); abbreviations that mostly mean their drug (APAP in labels, MTX, HCTZ, CPFX) keep working.

## Why

Review of tickets 1442 and 1451 (jobs m5:413, m5:414, blue:157): nine finished-lookup names are 3 or 4 capital letters; ABC, ASA, MPH and MFF return mostly other meanings, so the reply is complete for the wrong thing, the same class as 1450 and 1451 (Ian, 2026-12-08: a reply complete for the wrong thing is a bug). Pepaxto's article search sends "MFF" and returns 1,520 articles where its other names found 86.

## Starts from

- Starts from: 1451's common-word filter in `common_words.rs` and where it applies; the reviewer's list of the nine abbreviations with their PubMed totals in the 1451 review verdict; which sources each search sends names to (PubMed, Europe PMC, trials, labels).

## Keeps

- Keeps: the typed name and the record's main and official names always sent; every deadline and source pace; replies for drugs whose names hold no such abbreviation.

## Proof

- Proof: a saved-reply case for abacavir whose article query no longer carries "ABC" (fails on main); a table of the nine abbreviations with source totals for each and the rule's decision; live totals for abacavir, aspirin, acetaminophen, methotrexate and four unaffected drugs on main and tip; the fast check.
