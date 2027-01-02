# 1766 — A count of zero obeys the same rule as an empty list

Status: OPEN.

Milestone: 1.1
Reader: yes, because a count of 0 tells a reader that nothing happened where the source has thousands.

Worth: A, wrong since before 1.0.4. After 1754, whose rule it uses.
Files: `crates/biomcp-query/src/status.rs` and where the three views are settled, `docs/cautions.md`, cases

## Outcome

The views that count obey the same rule as lists: a zero under an option that takes the source's own words isn't `complete`, and the reply says so.

## Problem

1754 mends searches that answer with a list and a total. Three views have no total and skip its rule. Found by its second reader on January 2, 2027, the same on main:

| Call | Today | The source's spelling |
|---|---|---|
| `search adverse-event ibuprofen --reaction diarrhea --aggregate received-year`, 2020 to 2022 | 0, 0, 0, `complete` | Diarrhoea: 2,306, 2,168, 2,487 |
| `search trial --sponsor MDACC --condition melanoma --site-count` | 0, `complete` | M.D. Anderson Cancer Center: 118 |
| `search trial --drug-stages pembrolizumab --sponsor MDACC` | "returned no trial for this drug" | the full name: 77 |

## Change

- The rule of 1754 is asked in one place for every reply, with what each view calls "nothing". No second rule and no second list of options.
- "Returned no trial for this drug" isn't said when another option could be the reason.
- Every view of every search command is looked at once; the ticket names which can answer "nothing" and how each is settled.

## Proof

- Red first: the three rows.
- The same calls in the source's spelling keep their counts and stay `complete`; a true zero (every word on the source's own list) stays `complete`.
