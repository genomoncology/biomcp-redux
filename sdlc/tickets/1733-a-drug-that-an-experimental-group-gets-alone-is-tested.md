# 1733 — A drug that an experimental group gets alone is tested

Status: COMPLETE.
Landed: d1ff6290b903d369fec05da524af70ae45729aea

Milestone: 1.1

## Outcome

`search trial --drug-stages NAME` counts a trial as testing the drug when an experimental group gets it alone, and each row says how many trials it set aside.

## Problem

In many trials the control group may switch to the new drug later. The registry then lists the drug in every group, and the call reads it as background.

| Asked | Answer on December 31, 2026 | Right |
|---|---|---|
| nucresiran | "no trial tests this drug" | Phase 3, NCT07052903 and NCT07223203 |
| 177Lu-PNT2002 | Phase 2 | Phase 3, NCT04647526 |
| NB003 | Phase 1 | Phase 2/3, NCT07379047 |
| CT-P55 | Phase 1 | Phase 3, NCT06630559 |

A drug that the registry files as `RADIATION` is never matched, although its name is the drug's: Metastron gets an unsettled Phase 2 instead of Phase 3 (NCT00024167).

`trials` leaves out trials where the drug is background, a comparator or not settled, and says so only when nothing else is there. Vioxx shows 5; the registry has 31.

## Change

- `every_arm_role` in `ctgov/stages/arms.rs`: when an arm of the type EXPERIMENTAL gets the drug and nothing else, of any type, the trial tests it, also when the comparator arm lists it too. Only the registry's coded fields decide; no text is read.
- An intervention of the type RADIATION counts when its name is one of the drug's names, by the rule that holds for the other types.
- A row says how many trials it set aside, apart: as background, as comparator, not settled.

## Proof

- The five drugs above, recorded: red before the change.
- What must stay background: metformin, carboplatin, pembrolizumab in add-on trials, prednisone. A trial that compares a drug alone with the same drug plus a new one: the old drug stays background when the arm with it alone is the comparator.
- An external beam of radiation, a scan and a dose in Gy match no drug.
- 60 names from all fields of medicine before and after; every changed row looked at.

## Where this stands

- **Changed.** A drug that an arm of the type EXPERIMENTAL gets and nothing else is tested, whatever the other arms list. The rule stands in `classify` and not in `every_arm_role`, so it also holds when a third arm lacks the drug (NCT01866319, pembrolizumab against ipilimumab). RADIATION is matched as OTHER is, and never listed in `added_with`. Three new counts: `trials_as_background`, `trials_as_comparator`, `trials_unsettled`; absent when none, without withdrawn trials.
- **Nothing else** means that no placebo is listed either, and that the intervention's own name is the drug's. "Placebo + metformin" is the control arm of NCT01528254. Other names don't count here: NCT00000620 lists metformin as another name of "Anti-hyperglycemic Agents", and IDegLira has insulin degludec as one.
- **What this leaves out.** A new drug with a placebo for the comparator, when the comparator arm lists the drug too, stays background (NCT03086343, upadacitinib): the registry's fields look the same as in NCT01528254. So does a drug that an arm names only by another name (NCT06878404, asked as JNJ-77242113).
- **Today's rule corrected on the way.** An intervention of the type OTHER or RADIATION that gives the drug with something else, such as "SBRT+Osimertinib", now differs from the drug alone.
- **Proof.** `tests/cases/trial/drug-stages-alone.yaml` failed before the change. 76 names, before and after, on the same recorded replies: 105 trials became tested and 2 stopped being so, methotrexate in NCT04745221 and temozolomide in NCT04856852, which both arms get. The pairs that reviews found wrong gave the same answers.
- **The registry can be wrong.** An experimental arm with a drug missing from its list counts for the drug that is left (NCT00727987, methotrexate).
