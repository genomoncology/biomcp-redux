# 1759 — Two names are one drug's salts only when a source says so

Status: WITHDRAWN.

Reason: No source states whether two names are one drug, so the rule needed about 890 more lines. Five small tickets take its place; the branch stays as evidence.

Milestone: 1.1
Reader: yes, because one salt or ester taken for another drug is a wrong clinical answer.

Worth: A, wrong in every release: names are cut by their last word.
Files: `crates/biomcp-types/src/drug/name_match.rs`, `crates/biomcp-query/src/drug/aliases/gate/identity.rs`, the callers in `ctgov/stages/names.rs`, MyChem's map, cases. Takes over 1730.

## Outcome

Two drug names are salts or forms of one drug only when a source states it. No name is cut by its last word.

## Problem

- 72 typed salt words decide it today. Of 4,940 ingredient names in FDA's product files they cut 1,185. For 95 a source gives another parent: a side-effect search for manganese chloride also sent "manganese" (1,114 reports, 155 of them with the typed name).
- `search trial --drug-stages "calcium gluconate"` answers Phase 4 from a trial of low-sodium oxybate; "potassium chloride" from one of potassium citrate; both `complete`. Potassium chloride is also called no drug at all, because both its words are salt words.
- DDInter has 22 more words and 18 typed pairs.

## Change

- The join is the parent molecule that ChEMBL states, which already comes with MyChem's record. Measure first how many of the 1,185 it answers alone. Only if that isn't enough, add RxNorm's "form of", asked live. Together they answer 1,124 (70,081 of 70,289 product rows).
- FDA's active moiety alone is the wrong join: it turns prednisone into prednisolone and valacyclovir into acyclovir. Both stand as cases.
- ChEMBL's license (CC BY-SA) doesn't let us ship its data: it is asked, not bundled.
- Where no source states a parent (61 names), the name is searched as typed and the reply says so. Where the source can't be read, the reply is `partial`.
- A name whose parent is a bare ion is a drug of its own: calcium gluconate isn't calcium, potassium chloride isn't potassium citrate.
- All the lists go, with their lines in `word_lists.txt`.

## Proof

- The whole files: every ingredient name of NDC and Drugs@FDA, and the 16,809 molecules with a phase in ChEMBL. What changes against main is read row by row; the counts stand here.
- Red first: manganese chloride, calcium gluconate, potassium chloride, potassium citrate, retinol acetate, clindamycin palmitate hydrochloride, strontium nitrate, one each of zinc, magnesium and iron.
- Unchanged: imatinib mesylate finds imatinib's trials and the reverse; metformin hydrochloride extended release; divarasib adipate; prednisone and prednisolone stay two drugs; lithium carbonate still finds trials that say only "lithium" where a source gives that name.
- Time and number of requests for a search by drug, before and after.
- Lines of code: fewer.
