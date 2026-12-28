# 1694 — The Purple Book finds a biologic without its four-letter ending

Status: OPEN.

Milestone: 1.0.4 and 1.1

## Outcome

A biologic is found in the Purple Book by its proper name without the four-letter ending, whether the name has one word or several.

## Why

With 1.0.3, `drug search` with `source: purple-book` answers `complete` with 0 for `trastuzumab deruxtecan` and `vusolimogene oderparepvec`. Both are in the list, as Enhertu's `fam-trastuzumab deruxtecan-nxki` and as `vusolimogene oderparepvec-wtpg`. `trastuzumab` finds its six products, so one word works. A false zero that says `complete` is the worst kind of answer.

## Change

- Find the cause first. `biologic_suffix_base` (crates/biomcp-adapters/src/purple_book/stored.rs) already takes the ending off; see why it doesn't for a name of several words.
- A name matches with or without its ending, and with or without FDA's prefix, such as `fam-` or `ado-`. Look through the whole list for all prefixes and endings that really occur.
- A search for `trastuzumab` keeps its six; the conjugates are other drugs and don't join them.
- When Drugs@FDA has nothing for a name that the Purple Book holds, the reply's next step names the Purple Book. That part is for 1.1.

## Proof

- Every proper name of the list, asked without its ending: found, and nothing else but products of the same base name. The number of names that failed before, and after.
- `trastuzumab`, `trastuzumab deruxtecan`, `ado-trastuzumab emtansine`, `vusolimogene oderparepvec` as cases, red before where they fail.
