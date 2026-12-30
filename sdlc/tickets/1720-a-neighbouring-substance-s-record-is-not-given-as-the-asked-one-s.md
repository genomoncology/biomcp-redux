# 1720 — A neighbouring substance's record is not given as the asked one's

Status: OPEN.

Milestone: 1.1.

## Problem

Some names open a neighbouring substance's interactions and the reply is `complete`. Asked on December 29, 2026; 1.0.3 and the 1.0.4 candidate answer alike:

| `get drug NAME interactions` | Record opened | Interactions |
| --- | --- | --- |
| salicylic acid | Choline salicylate | 218 |
| ferric oxyhydroxide | Iron Dextran | 19 |
| lithium citrate | Lithium carbonate | 642 |
| calcium | Calcium acetate | 83 |
| zinc | Zinc acetate | 100 |

For `calcium` and `zinc` the reply says nothing about it. For the first three a notice names the other record, but not that it is another substance. Copper, magnesium and `SODIUM PHOSPHATE, DIBASIC, ANHYDROUS` (opens the monobasic salt) are of the same kind.

## Outcome

Whoever asks for one substance and gets another one's record is told so at the top, and the status is not `complete`.

## Rules

- A record is the asked substance's own only by the test that ticket 1719 brought in (`aliases/gate/identity.rs`). No second set of rules beside it.
- Another salt of the same active part, such as the two lithium salts, stays shown, with that said. Another substance, such as choline salicylate for salicylic acid, is offered as a call, not given as the answer.
- A bare metal or mineral name lists the salts that the source holds.

## Proof

- The names above as cases, red before.
- The 1,162 ingredient names compared as in 1719: only pairs of this kind change, and each is read by eye.

## Two more of the same kind, in one ticket

Taken in on December 30, 2026 from 1721 and 1723: the same files, the same data and the same comparison of names.

**A route (was 1721).** A pair of drugs names another form of the same drug if DDInter lists a stronger interaction for it. Routes were left out: "(topical)", "(ophthalmic)", "(nasal)", "(otic)". In 1,841 pairs a route's record lists more than the plain one, 50 of them Major.

- Read the 50 first, by eye, and write down which of them a clinician would want to see. If they are noise from DDInter's filing, leave routes as they are and keep that table here.
- If they matter: the same rule and place as in 1719, for Major only.

**Isotopes, live vaccines, bowel preparations (was 1723).**

- `get drug lumefantrine interactions --partner Moviprep` offers `polyethylene glycol (3350)`, Moderate, `complete`. The record "(3350 with electrolytes)" lists Major and isn't named. A product with PEG 3350 and any electrolytes offers the electrolytes record, or both.
- `get drug clozapine interactions --partner "sodium phosphate, monobasic"` is `partial` because the radioactive "(p32)" record lists the pair as Major; 144 partners are affected. Inactivated typhoid vaccine shows the live vaccine's Major the same way. Isotopes, and live against inactivated vaccines, are named apart, without a level, as a different substance is. Decide it by the words in DDInter's own 190 families, read once by hand, not by a general guess.
- GaviLyte-G and GaviLyte-C open what GaviLyte-N opens.

Proof for both: the pair comparison of 1722 again, in which only the families named here change; the 50 route pairs both ways; 2,000 other pairs byte for byte as before.
