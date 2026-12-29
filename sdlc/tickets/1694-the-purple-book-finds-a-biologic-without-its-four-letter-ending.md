# 1694 — The Purple Book finds a biologic without its four-letter ending

Status: COMPLETE.
Landed: 00e1d74e0811e93b5ef05adf1ee2c9e5d8863737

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

## Where this stands

- **What changes:** a Purple Book search also matches a proper name without its four-letter ending, and without FDA's prefix when the rest names no other product. The notice names products that combine the ingredient asked with another.
- **What gets deleted:** the special case that dropped the ending only for copies without a named original, and the reading of an imported list through its stored keys.
- **What proves it:** every proper name of the shipped list asked without its ending, the named cases, and a list imported by the real 1.0.3 and searched by the new version.

**Done.** Nothing is left open except the part for 1.1. Asked of 1.0.3 and of this branch:

| | 1.0.3 | This branch |
|---|---|---|
| Names without their ending that find nothing, shipped list | 169 of 198 | 0 |
| The same, in a list imported by the real 1.0.3 and not imported again | 169 of 198 | 0 |
| Names without FDA's prefix that find nothing | 3 of 5 | 0 |
| Answers that lost a product or changed their reference product, of 1,046 names | | 0 |
| Names without their ending that also find a product of another base name | | 0 |

- **Red before:** the sweep over all shipped names gave 179 wrong answers, and the named cases and the imported list failed. The review's four points failed on the code before they were mended.
- **Green after:** the Purple Book and CBER cases, the adapter test for dropped fields, the ratchets, and Clippy for `biomcp` and `biomcp-adapters`. The full check has not run.
- **The searches that say which original a copy belongs to** answer as before.

**Ten names that found something find one product more.** Each is an original licence with an ending, under the same base name:

| Name | Joins |
|---|---|
| `Albumin (Human)` | Albuminex |
| `Antihemophilic factor (recombinant), PEGylated` | Jivi |
| `Immune Globulin Intravenous (Human)` | Panzyga |
| `Immune Globulin Subcutaneous (Human)` | Cutaquig |
| `bevacizumab` | Lytenava |
| `coagulation factor VIIa (recombinant)` | Sevenfact |
| `collagenase clostridium histolyticum` | Qwo |
| `denileukin diftitox` | Lymphir |
| `infliximab` | Zymfentra |
| `insulin lispro` | Lyumjev |

The reach cases for `bevacizumab` and `infliximab` expected the old totals and now expect these, taken from FDA's list.

**Assumed and not measured:** a search in an imported list now reads all its rows, so it takes longer than one in the shipped list: 1.7 against 0.9 seconds in an unoptimised build on a busy machine. The released build was not timed. 1.0.3 takes about 0.05 seconds on a quiet machine.

## Report

### A list that a user has already imported

Only an imported list has a stored index; the shipped list is read from the program itself. The keys are written once, at import. Nothing rebuilds them: there is no version of the stored form, and importing the same month again is refused as not newer. So a fix in the keys alone would have missed every such user until FDA's next month.

A search now reads all rows of the imported list and matches them itself, so the age of the keys doesn't matter and no new import is needed. The shipped list was always read this way. Nothing changed in `biomcp-fetch`. The keys are still written, because an older version can read the same store.

### The other places that look a biologic up by name

| Place | Finding |
|---|---|
| `purple_book/cber.rs`, `cber_product` | Same fault, fixed. FDA's list of CBER licences has 42 rows with an ending. `search drug "valoctocogene roxaparvovec" --source drugsfda` answered `complete` with 0, and `get drug ... approvals` answered `absent`; with `-rvox` both name the Purple Book licence. A name that belongs to several licences still chooses none. |
| `drug/cber.rs`, `resolve/named.rs`, `name_pages/native.rs`, `markets/read.rs` | They look up through `cber_product` and have no matching of their own. |
| `label_choice.rs` | Asks by BLA number, never by name. |

### The review's four points

| Point | Mended |
|---|---|
| `smallpox` called Jynneos a combination with another ingredient | No claim for names that list diseases, groups or tissues |
| `Immune Globulin Intravenous, Human, 10% Solution` found nothing | An ending is also read before a comma. In the shipped list and the CBER list, QIVIGY is the only such name |
| `berahyaluronidase alfa-pmph` didn't name Keytruda Qlex | An ingredient is compared with and without the ending |
| `Immune Globulin Infusion (Human)` and `chloramphenicol` named no combination | "with" separates ingredients too: Hyqvia and Elase-chloromycetin are named |

### Notes

- The list has a fourth prefix, `Ziv-Aflibercept` (Zaltrap). The rule covers it, and `aflibercept` doesn't gain it, since that is another product's name.
- In a combination, "and" and "with" separate ingredients, and a comma does only in FDA's form `a, b, and c`. Elsewhere it sets off a property (`fecal microbiota, live`).
- Vaccines, toxoids, antitoxins, pollens, allergens and cell products get no claim: their names list diseases, groups or tissues.
- `FESILTY` is printed as `fibrinogen, humanchmt`, without the hyphen. Its ending can't be told from the name, so it is found only as printed or by brand.
- `biologic_suffix_base` in `biomcp-types` is the one function that takes the ending off. It is public, so 1699 can call it.
- The part for 1.1 is left out.
