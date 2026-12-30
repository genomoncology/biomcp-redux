# 1722 — Another form's stronger interaction is named whichever form was opened

Status: COMPLETE.
Landed: 90fc34058c7aa3e9a5f56aefd63dd744e4494a67

Milestone: 1.0.4.
Worth: A, because a reply shows a level that is too low, and version 1.0.3 showed none.

## Problem

Found in the last review of 1.0.4, on the program with ticket 1719.

1. `get drug amiodarone interactions --partner Golytely` (NuLYTELY, Colyte) shows Moderate, from "Polyethylene glycol (3350)". These products are PEG 3350 with electrolytes, which DDInter holds as a record of its own, with amiodarone at Major. The reply names that record but neither its level nor a call. 33 partners are Major there and Moderate here, among them dofetilide, sotalol, quinidine and methadone. 1.0.3 couldn't resolve the name.
2. `get drug lomefloxacin interactions --partner "insulin lispro protamine"` is `complete`, 0. It names plain Insulin lispro, but not that this one lists the pair as Major. The same for "paclitaxel protein-bound", "heparin flush", "doxorubicin liposomal", "amikacin liposome" and "insulin aspart protamine".
3. `get drug Afrezza interactions --partner Arikayce` is `complete`, 0. DDInter lists the inhaled insulin with liposomal amikacin as Moderate: both sides are forms.

## Cause

`higher_forms` in crates/biomcp-adapters/src/ddinter/pairs.rs returns at once when the opened record's own name has a bracket, and it compares the forms of one side at a time.

## Rule

- 1719's rule holds for every member of a family, whichever was opened: another form that lists the pair at a higher level, or lists it where the opened one doesn't, is named with its level and call, and the reply is `partial`. Forms on both sides are compared with each other as well.
- A record asked for by its own full name, bracket included, or by its ID, stays as it is.
- When a brand's ingredients are exactly PEG 3350 with electrolytes, the record "(3350 with electrolytes)" is the one that opens. Only if that comes out of what is already read; otherwise the first rule is enough.
- Routes stay out (1721).

## Proof

All pairs of all families, both directions, by the program of ticket 1719, now for every member and for forms on both sides: named, level right, call works. 2,000 other pairs and the 93 plain names byte for byte as before. Cases for the three calls, MiraLAX unchanged, and a record asked by its full bracketed name unchanged.

## Where this stands

In 1719, `ddinter/pairs.rs:216` returned early for any opened name containing a parenthesis. At `ddinter/bundle.rs:138` each comparison fixed the opposite endpoint. The tests opened the base and checked one side at a time, so a row filed under two other forms was invisible.

The pair check now runs where the original question and both selected IDs are available. It searches the installed DDInter index for both family names together and compares whole names and IDs in either row order. It uses the original pair level before paging. It keeps a side fixed when the user typed the ID or the full bracketed name. The same check serves plain names, aliases, brands and forms typed without parentheses, in both directions. Route variants remain outside this change.

A stronger alternative or a listed alternative to a missing pair makes the reply partial. The selected rows stay intact. The reply names up to three alternatives, highest levels first, counts the rest and offers a call for each one shown. A level of Unknown stays Unknown. The calls use exact IDs when a name could be split at a comma or could reopen a family. No other source is asked to compare forms.

The ingredient lookup recognizes the complete observed lists for PEG 3350 with potassium chloride, sodium bicarbonate and sodium chloride, with or without sodium sulfate. It uses the combined record only when DDInter has it. A current listing showing PEG 3350 alone identifies the separate single-ingredient product. This keeps the MiraLAX reply unchanged. A plain unbracketed ingredient name still gets the comparison.

### Counts before the change

Of 5,231 distinct unordered pairs across 25 families with differences, 4,941 had no row and 290 had a Moderate row. The table counts each pair once per applicable group at its highest qualifying level. The groups overlap.

| Comparison | Major | Moderate | Minor | Unknown | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| All affected pairs | 981 | 1,247 | 115 | 2,888 | 5,231 |
| A selected special form changes | 808 | 987 | 109 | 2,888 | 4,792 |
| Both selected records are special forms | 60 | 61 | 7 | 52 | 180 |
| Both sides change | 43 | 43 | 5 | 52 | 143 |
| Only changing both sides finds a difference | 2 | 11 | 1 | 52 | 66 |

Holding the other record fixed as in 1719 gives 450 comparisons from a selected base and 4,720 from a selected special form. The latter are 802 Major, 974 Moderate, 108 Minor and 2,836 Unknown.

### Proof

- Four replays failed on 59adfe1a20. GoLYTELY showed Moderate, the protamine and two-form notices were missing, and five insulin forms had no summary. The explicit name, ID and MiraLAX controls passed before and after.
- Against amiodarone, GoLYTELY, NuLYTELY and Colyte open DDInter1487 at Major. MiraLAX keeps its original Moderate row. With lomefloxacin, insulin lispro protamine keeps its own zero rows and names Insulin lispro at Major. Afrezza with Arikayce names both forms at Moderate. All 12 suggested form calls from the direct checks worked.
- The program answered all 5,231 affected pairs in both directions over MCP. All 10,462 replies were partial, retained the selected rows and named the highest alternatives at the published levels. All 11,224 offered calls returned the stated pairs and levels. The three-form limit and remaining count applied in 152 replies.
- The original 2,000 random pair commands and 93 plain names gave byte-identical output against 59adfe1a20. Six of those random pairs have a difference when the parentheses are removed. The original questions explicitly select their forms and stayed unchanged.
- On e5a1906591, all 24 focused cases and 1,029 cases in the requested groups passed, with two ignored in the latter. The 100 query tests, 21 adapter library tests, eight active structural checks, Clippy, formatting, generated pages and compatibility passed.

The 1722 proof directory contains the extended scripts and commands in `pair-proof.md`, the counts in `pair-counts.txt`, and the comparisons in `pair-level-checks.tsv`, `pair-followups.tsv` and `pair-byte-checks.tsv`. The 1719 files are unchanged.
