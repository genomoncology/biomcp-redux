# 1730 — A mineral salt's stage isn't taken from another salt

Status: WITHDRAWN.

Reason: Taken over whole by biomcp-redux/1759: salts are joined by the parent a source states, and its cases (potassium chloride, calcium gluconate) stand there.

Milestone: 1.1
Reader: yes, because one salt's stage could be given for another's.

## Outcome

`search trial --drug-stages NAME` doesn't take one mineral salt for another.

## Problem

Asked on December 31, 2026, with `complete` each time:

| Asked | Answer | What the trial tests |
|---|---|---|
| calcium gluconate | Phase 4, NCT05837091, 202 trials | low-sodium oxybate, a sleep drug |
| potassium chloride | Phase 4, NCT06966635, 81 trials | potassium citrate |

Zinc, magnesium and iron salts are mixed as well. The shared rule for salts, `salt_base` in `biomcp-types/src/drug/name_match.rs`, never reduces a mineral salt to its ion. `strip_affixes` in `ctgov/stages/names.rs` takes the salt word off before that rule is asked, so "calcium gluconate" is searched as "calcium". `is_non_drug_piece` in the same file also calls "potassium chloride" no drug at all, because each of its words is a salt word.

## Change

There is one rule for salts, the shared one. `strip_affixes` removes only forms, doses and routes. A name made of salt words alone, such as potassium chloride, is a drug. No new list and no longer list.

## Proof

- A whole source: every salt of a mineral that FDA's substance file lists, starting from FDA's rows. None gets another salt's stage.
- Cases that fail first: calcium gluconate, potassium chloride, potassium citrate, potassium nitrate, and one each of zinc, magnesium and iron, asked together and alone. Each row's trial tests that salt.
- What must stay: imatinib mesylate finds the trials of imatinib and the reverse; divarasib adipate, erdafitinib tablets, metformin hydrochloride extended release; lithium carbonate still finds trials that say only "lithium", because NCI gives that name.
- 40 other names before and after, each changed row looked at.
