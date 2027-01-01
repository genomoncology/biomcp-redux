# 1740 — When a trial tests a drug alone and in combination

Status: COMPLETE.
Landed: 551f469d68d76864d778b34faa6fd86e766352aa

Milestone: 1.1
Reader: yes, because a trial's drug could count as tested when it isn't, or the other way round.

Worth: A, a wrong answer on main since December 31, 2026; in no release.
Files: `crates/biomcp-adapters/src/ctgov/stages/`, the NCI adapter, trial query, recorded cases, the ClinicalTrials.gov cautions, trial guide, release notes, changelog and comparison in `sdlc/records/1740.md`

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

- An experimental arm gives the drug alone. If no arm combines it with another treatment, the trial tests it. A placebo counts as neither the drug nor another treatment.
- If another arm combines it with another treatment, count the trial as tested when every arm that gets the drug is experimental. Both arms of NCT06040541 get zoldonrasib.
- Also count it as tested when every arm giving the combination is experimental and at least one arm lacks the drug. KEYNOTE-048 (NCT02358031), CheckMate 227 (NCT02477826) and HIMALAYA (NCT03298451) qualify.
- Otherwise count the trial in `trials_unsettled`. Show a higher phase in `unsettled_higher_phase` and a tie with the highest tested phase in `unsettled_same_phase`.
- Keep matches by a RADIATION intervention’s own name. When only an alias matches, check once per drug whether NCI places it under Radiopharmaceutical Compound (C1446) at any depth. If so, the intervention is the drug. Otherwise the arm gives the drug with radiation. That entry alone can establish background or leave the role unsettled. Keep the trial visible even when NCI is unavailable and mark an unread source as missing.
- No text of a label or description is read, and no word list is added.

## Proof

- The trials in the problem table no longer count as tested. Warfarin and methotrexate have another headline trial that tests them.
- Zoldonrasib (NCT06040541), sotorasib (NCT03600883), MK-1084 (NCT05067283) and HRS-4642 (NCT06620848) count as tested.
- KEYNOTE-048, HIMALAYA and CheckMate 067 (NCT01844505) count as tested. CheckMate 067 lists placebo for nivolumab in the arm without nivolumab.
- CT-P55, 177Lu-PNT2002 (NCT04647526), NB003 (NCT07379047) and nucresiran (NCT07223203): the Phase 3 trial (Phase 2/3 for NB003) is still in the reply, as not settled, with its number and link. NCT07052903 (nucresiran against a placebo that lists it too) stays tested.
- Azedra reaches Phase 2 in NCT00874614. Etoposide is background in NCT03214003.
- Metastron (NCT00024167) keeps its Phase 3; RYZ101 (NCT05477576) and 131I-MIBG (NCT03126916) too.
- 1733's 76 names and 40 of your own from all fields of medicine, before and after: every trial that changed is looked at in its record.

## Where this stands

- Azedra failed first. It now reaches Phase 2. Etoposide is background. With NCI disabled, Azedra stays visible and the reply is partial.
- Of 838 names in 3,510 radiation entries with aliases, 735 fall under C1446. The reference included 22 more under Radioisotope. The Rust matcher found 72 direct matches and 766 alias-only matches, of which 670 qualified under C1446.
- [Comparison](../records/1740.md) of 119 complete searches, including 40 additional names. Of 563 earlier pairs, 458 stayed tested and 84 stayed unsettled. The 21 radiation pairs now show two tested, five background and 14 unsettled. One additional pair changed. Both arms list cisplatin in NCT05749042, so it moved from tested to background. No headline changed. The exact 76 names from 1733 were unavailable.
