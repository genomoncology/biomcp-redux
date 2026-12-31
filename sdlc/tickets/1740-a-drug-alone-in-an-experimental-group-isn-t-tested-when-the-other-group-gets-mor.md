# 1740 — A drug alone in an experimental group isn't tested when the other group gets more

Status: OPEN.

Milestone: 1.1
Reader: yes, because a trial's drug could count as tested when it isn't, or the other way round.

Worth: A, a wrong answer on main since December 31, 2026; in no release.
Files: `crates/biomcp-adapters/src/ctgov/stages/`, its cases

## Outcome

`search trial --drug-stages NAME` calls a trial "tested" only when the registry's fields settle it. Where they allow two readings, the trial is shown as not settled.

## Problem

Since 1733 a drug counts as tested when an experimental arm gets it alone, whatever the other arms get. A fresh reader found 11 wrong pairs on December 31, 2026, and the program before had none of them as tested.

| Asked | Answers | Really tests | Arms |
|---|---|---|---|
| warfarin | Phase 4, NCT06655376, as its headline | leaving out aspirin | warfarin; warfarin + aspirin |
| methotrexate | Phase 4, NCT06653634, as its headline | stopping treatment | methotrexate; methotrexate + TNF inhibitor |
| methotrexate | tested, NCT00808509 | stopping adalimumab | methotrexate; adalimumab + methotrexate |
| methotrexate | tested, NCT00727987 | golimumab, missing from one arm's list | |
| tamoxifen | tested, NCT07762885 | leaving out radiotherapy | tamoxifen; radiotherapy + tamoxifen |
| dexamethasone | tested, NCT03692754 | atorvastatin | dexamethasone; atorvastatin + dexamethasone |
| etoposide, cisplatin | tested, NCT03214003 | two ways of radiotherapy | both arms get the same drugs, listed only as other names of the radiation |

A new drug whose control group may switch to it later has the same fields: CT-P55 alone; Cosentyx + CT-P55 (NCT06630559). No coded field tells the two apart.

## Change

- An experimental arm gets the drug alone and no other arm gets it with something else: tested. A placebo isn't something else.
- Another arm gets it with something else: tested when all such arms are experimental and at least one arm doesn't get the drug at all, as in KEYNOTE-048 (NCT02358031), CheckMate 227 (NCT02477826) and HIMALAYA (NCT03298451).
- Otherwise, when a comparator arm combines it or every arm gets it, the trial is not settled. It counts in `trials_unsettled` and can be the `unsettled_higher_phase`, as such trials are today.
- An intervention of the type RADIATION matches a drug by its own name only, never by its other names. When it doesn't match, it counts as something else that the arm gets.
- No text of a label or description is read, and no word list is added.

## Proof

- The trials above, recorded: red before the change. None is tested, and warfarin and methotrexate have another headline trial that really tests them.
- CT-P55, 177Lu-PNT2002 (NCT04647526), NB003 (NCT07379047) and nucresiran (NCT07223203): the Phase 3 trial is still in the reply, as not settled, with its number and link. NCT07052903 (nucresiran against a placebo that lists it too) stays tested.
- Metastron (NCT00024167) keeps its Phase 3; RYZ101 (NCT05477576) and 131I-MIBG (NCT03126916) too.
- 1733's 76 names and 40 of your own from all fields of medicine, before and after: every trial that changed is looked at in its record.
