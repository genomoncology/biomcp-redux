# 1720 — A neighbouring substance's record is not given as the asked one's

Status: OPEN.

Reason: Landed without its code on December 30: the branch had not been pushed
Landed: b14365f6d63a95bc7373f782449c9f62f50e8469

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

## After this one

Two more rules on the same data follow as tickets of their own once this has landed: a stronger interaction listed only for one route, and isotopes, live vaccines and bowel preparations.
