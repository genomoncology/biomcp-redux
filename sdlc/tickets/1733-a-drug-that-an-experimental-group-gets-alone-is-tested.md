# 1733 — A drug that an experimental group gets alone is tested

Status: OPEN.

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
