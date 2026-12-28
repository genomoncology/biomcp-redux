# 1694 — The Purple Book finds a biologic without its four-letter ending

Status: OPEN.

Milestone: 1.0.4

## Outcome

A biologic is found in the Purple Book by its proper name without the four-letter ending, whether the name has one word or several.

## Why

FDA gives newer biologics a proper name with an ending of four letters, and nobody types it. With 1.0.3, `drug search` with `source: purple-book` answers `complete` with 0 for `teclistamab`, `tarlatamab`, `emapalumab`, `sacituzumab govitecan`, `trastuzumab deruxtecan` and `vusolimogene oderparepvec`. All are in the list, with their ending. A false zero that says `complete` is the worst kind of answer.

Counted in the packed list of November 2026: 671 proper names, 272 with an ending. They make 198 names without it, and 169 of those are no product's full proper name, so today they find nothing. All 169 belong to originals, licence type 351(a).

## Cause

`Stored::product_keys` (crates/biomcp-adapters/src/purple_book/stored.rs) adds the name without its ending only through `unlinked_base`, and that is limited to copies whose original FDA left blank. The matching and the index both use these keys.

## Change

- Every product is also found by its proper name without the ending, whatever its licence type.
- FDA's prefixes in the list are `ado-`, `fam-` and `tbo-`, one name each. A name is also found without its prefix, unless the rest is another product's name: `trastuzumab deruxtecan` and `trastuzumab emtansine` find theirs, `filgrastim` doesn't gain `tbo-filgrastim`.
- `trastuzumab` keeps its six products; the conjugates are other drugs and don't join them.
- Products that combine the asked ingredient with another, such as Keytruda Qlex, Darzalex Faspro and Phesgo, are named in one notice with their brand and number, so that a complete answer for `pembrolizumab` doesn't hide them. They don't join the rows or the total.
- The searches that say which original a copy belongs to (`reference_named`, `matches_reference`) answer as before. If the wider match reaches them, show each changed answer.
- The other places that look a biologic up by name (crates/biomcp-query/src/drug/name_pages/native.rs, cber.rs, label_choice.rs, resolve/named.rs) are read for the same fault.
- Only for 1.1: when Drugs@FDA has nothing for a name that the Purple Book holds, the reply's next step names the Purple Book.

## Proof

- Every proper name of the list, asked without its ending: found, and nothing else but products of the same base name. The number of names that failed before, and after.
- `trastuzumab`, `trastuzumab deruxtecan`, `ado-trastuzumab emtansine`, `vusolimogene oderparepvec` as cases, red before where they fail.
