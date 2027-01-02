# 1759 — Two names are one drug's salts only when a source says so

Status: OPEN.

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

## The rule

1. Only a form and its own base are one drug: ChEMBL states one as the other's parent or active molecule, and the base stands as a component of its own in the form's structure (InChI). A hydrate is the molecule itself.
2. Where the base is bound into one molecule, as in an ester, NCI's "Has_Free_Acid_Or_Base_Form" must state it too: abiraterone acetate is abiraterone.
3. Where ChEMBL is silent, NCI decides. Silent means that the form is a molecule of a known type, its own parent, and no other active molecule is named. Where ChEMBL names another one, NCI doesn't decide: isosorbide dinitrate (nitric oxide) isn't isosorbide.
4. Two names whose structures carry different isotope layers are two drugs: deutetrabenazine, sodium fluoride F-18.
5. Two forms of one base are never one drug by that alone. Edetate calcium disodium treats lead poisoning; edetate disodium in its place has killed. No source tells such pairs from harmless ones, so they stay apart: ChEMBL gives metoprolol succinate and tartrate one parent, FDA and NCI give the two edetates one base.
6. No word of a name is read. NCI is asked with the names themselves, never with a drug's other synonyms: one wrong synonym there would make atenolol allopurinol.

The reply has three cases. One drug: searched together, and the form and the source are named. Stated by one source only, or returned by the source and tied by none: offered with its call, reply `partial`. Nothing stated: searched as typed, and the reply says so. A source that can't be read makes the reply `partial`, never "no other form".

A search for a form covers the form and its base, and says so; the other forms are named with their calls and not searched under their names. A search for the base covers its forms, as today. Which record `get drug` opens is another ticket's.

ChEMBL is asked through MyChem's copy and never shipped (CC BY-SA). RxNorm isn't added: its "form of" makes trastuzumab deruxtecan a form of trastuzumab.

## Counts

Of the 4,940 ingredient names of NDC and Drugs@FDA main cuts 1,184; for 1,130 the base is a real name.

| | Names | Product rows | Trials |
|---|--:|--:|--:|
| One drug | 1,029 | 68,056 | 9,967 |
| Offered | 22 | 493 | 600 |
| Tied by no source | 79 | 1,171 | 118 |

Of 1,195 pairs of names on the market with a common base, 143 that one parent for both would have tied stay apart. One name loses its own base by that: methylene blue anhydrous, one row.

Of ChEMBL's molecules with a phase and NCI's 2,583 statements, 476 ties are new, 181 of them of names on the market. All were read. None on the market is wrong but for the kind that is accepted, a part of the substance taken for the whole: silver sulfadiazine, carbamide peroxide, ethanolamine oleate, ranitidine bismuth citrate.

What gets worse, by product rows:

- Offered instead of opened: dexamethasone sodium phosphate (164), prednisolone sodium phosphate (85), eslicarbazepine acetate (84), hydrocortisone sodium succinate (45), fluorescein sodium (26), fludarabine phosphate (20, and 472 trials), betamethasone sodium phosphate (14) and acetate (12), peginesatide acetate (8), chloramphenicol sodium succinate (6), imetelstat sodium (6), hyaluronate sodium (4), gadoxetate disodium (3), nusinersen sodium (3), and eight more with one or two rows.
- Tied by no source, searched as typed: amphetamine aspartate monohydrate (221), dextrose monohydrate (212), hydrocortisone acetate (177), carboxymethylcellulose sodium (68), nitrofurantoin monohydrate (66), esomeprazole magnesium dihydrate (51), gadoterate meglumine (37), vitamin A acetate (36), cortisone acetate (28) and 69 smaller ones. About a dozen of these are right, for their base is a mineral: manganese sulfate.

## Change

- One function answers "are these two names one drug", and every caller uses it.
- The 23 functions and lists that cut names go, with their lines in `word_lists.txt`: 381 lines. The code ends shorter than main's.
- MyChem is asked once more, with a request of its own, only when two names have to be compared, so the recorded replies of the name lookup stay. NCI is asked only where ChEMBL's word isn't enough, and once for a name in one reply.
- In `ctgov/stages/names.rs` only the salt words go. Placebo and sham, forms, routes and doses stay.

## Proof

- The whole files: every ingredient name of NDC and Drugs@FDA, and the 16,809 molecules with a phase in ChEMBL. What changes against main is read row by row; the counts stand here.
- Red first: isosorbide dinitrate, deuruxolitinib, abiraterone acetate, eslicarbazepine, heparin sodium, silver sulfadiazine, manganese chloride, calcium gluconate, potassium chloride, potassium citrate, retinol acetate, clindamycin palmitate hydrochloride, strontium nitrate, one each of zinc, magnesium and iron; edetate calcium disodium, Calcium Disodium Versenate, edetate disodium, Bicillin L-A, Bicillin C-R, penicillin G potassium, dibasic and monobasic sodium phosphate, calcium chloride.
- Unchanged: imatinib mesylate finds imatinib's trials and the reverse; metformin hydrochloride extended release; divarasib adipate; prednisone and prednisolone stay two drugs; lithium carbonate still finds trials that say only "lithium" where a source gives that name.
- Time and number of requests for a search by drug, before and after.
- Lines of code: fewer.

## Where this stands

- Changes: the source that states it decides, instead of the last word of a name.
- Deleted: the 72 and 11 words, the 22 words and 17 pairs for DDInter, and the functions that read them.
- Proves it: the whole files above, and the named cases, red on main.
- Done: the measurement, the rule and the code; cases and replies are under way.
