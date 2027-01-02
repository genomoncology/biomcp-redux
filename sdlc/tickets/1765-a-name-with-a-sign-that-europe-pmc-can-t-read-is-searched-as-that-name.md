# 1765 — A name with a sign that Europe PMC can't read is searched as that name

Status: OPEN.

Milestone: 1.0.6, then 1.1
Reader: yes, because an article search can answer `complete` with papers missing.

Worth: A, wrong in 1.0.4 as in 1.0.5.
Files: `crates/biomcp-types/src/query/` (where the words for Europe PMC are written), its cases

## Outcome

A name that holds a sign Europe PMC can't read is searched there as that name, and the filters stay filters.

## Problem

Europe PMC doesn't refuse words that its parser can't read. It reads the whole line as plain words, the filters too. Asked at Europe PMC on January 2, 2027; "since 2024" and "before 2024" should add up to all:

| Words | All | Since 2024 | Before | Missing | In quotes: all = since + before |
|---|---|---|---|---|---|
| `BCR::ABL1` | 14,196 | 735 | 2,008 | 11,453 | 12,574 = 3,703 + 8,871 |
| `[18F]FDG` | 65,551 | 2,454 | 8,667 | 54,430 | 47,454 = 13,035 + 34,419 |
| `KRAS^G12C` | 9,160 | 698 | 2,231 | 6,231 | 6,332 = 3,520 + 2,812 |
| `HLA-A*02:01` | 0 | 0 | 0 | | 6,838 = 2,403 + 4,435 |

Read right as typed: `BCR-ABL1`, `TNF-α/β`, `p.V600E`, `c.1799T>A`.

## Change

- An unquoted name that holds such a sign goes out in quotes, by the same function that already quotes hyphenated names, and the reply says so as it does today.
- Which signs, is measured at Europe PMC one by one, in front, in the middle and at the end of a name, with and without a filter. The rule names signs, never names.
- Europe PMC's own field searches that a person types (`AUTH:Turner`, `EXT_ID:17611497`), its wildcard at the end of a word (`imatin*`), typed quotes, brackets, AND, OR and NOT stay as they are.

## Proof

- Red first: the four rows.
- Every sign on a keyboard plus the ones above, before and after: with a date filter, "since" plus "before" equals "all". What doesn't is named here.
- At least 60 real names with signs from HGVS, HLA, fusions, tracers and ISCN; names without signs keep their count.
