# 1762 — A typed salt or brand opens its own record

Status: OPEN.

Milestone: 1.0.6, then 1.1
Reader: yes, because a person who asks for one drug could be shown another one.

Worth: A, wrong in 1.0.4 and in 1.0.5.
Files: `get drug`'s choice among MyChem's records (`crates/biomcp-adapters/src/mychem`, `crates/biomcp-query/src/drug`), cases

## Outcome

A typed drug name or brand opens its own record when the source has one. A salt's reply never lists another salt of the same base as one of its other names without saying so.

## Problem

Asked on January 2, 2027, in 1.0.4, in 1.0.5 and on main: `get drug "edetate calcium disodium"` and its brand `"Calcium Disodium Versenate"` open Edetic acid, `complete`. The reply lists "edetate disodium" among the other names. Edetate calcium disodium treats lead poisoning. Edetate disodium is another drug, and confusing the two has killed patients. MyChem holds further records for the typed name, which stand only as calls under `alternatives`. `get drug "Bicillin L-A"` opens benzylpenicillin and never says "benzathine".

## Change

- Among the records that carry the typed name, the one whose own name or stated salt form it is comes first, before a base that lists it as a synonym. Which field of the source says so is measured first, over the whole source.
- When only the base has a record, it opens, and the reply says in a sentence that the typed form has none of its own, and names the typed form.
- Names that belong to another form of the same base don't stand as plain other names.
- No drug is named in the code. No list, no word of a name decides.

## Proof

- Whole source: every ingredient name and brand in FDA's product directory and Drugs@FDA that names a salt or another form. How many open another form's record marked `complete`, before and after, with the worst by name.
- Every name that opens its own record today still does.
- A source that can't be read gives `partial`, never another drug.

## Where this stands

- What changes: the last step of a typed `get drug NAME` opens the MyChem record whose own main name is the typed name, or the one ingredient FDA states for the brand, with its salt. If that record wasn't among the rows read, one more request asks MyChem's four main-name fields for it. The base's record is the first next call. Only the card and `xrefs` read that record; every other section, and every search, uses the same names as before.
- What gets deleted: nothing. The reply keeps every field; the sentence stands in `name_resolution.reason`.
- What proves it: the new case `drug/own-salt-record`, the changed cases `drug/substance-card` and `same-question/drug-own-name`, and the same names asked of the old and the new program.
- Left out: in 113 of 2,051 counted ingredient names, the opened record itself still lists another form's name. No field of MyChem's record marks such a name as another form's, so telling them apart would need a list. Where the reply opens the salt's record in place of the base's, or has none to open, its sentence names the typed form and says that a listed name can belong to another salt or form, which can be another drug. 62 of the 113 open the same record as before and get no such sentence.
- The code is written but not compiled, and the cases have no recorded replies yet.
