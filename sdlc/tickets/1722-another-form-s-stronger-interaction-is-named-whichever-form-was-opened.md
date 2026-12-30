# 1722 — Another form's stronger interaction is named whichever form was opened

Status: OPEN.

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
