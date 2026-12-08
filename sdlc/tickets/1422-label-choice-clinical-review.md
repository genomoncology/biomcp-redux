# 1422 — label-choice-clinical-review

Status: OPEN. Waits on a clinical reviewer named by Ian.

Milestone: 10

## Outcome

When one name has several FDA labels, the label BioMCP opens first is one a clinician would expect, by a rule a clinical reviewer has approved and that is written down with its reasons. Cases the rule must settle: adalimumab and Humira (one label for both), valproate, valproic acid and divalproex, minoxidil (oral over topical for safety sections), brand prefix matches (Sudafed, Lamisil), and the ingredient fallbacks (Coumadin to Jantoven, Zyban to WELLBUTRIN XL, Glucophage to Glumetza).

## Why

1414 made label replies honest (partial, with other labels offered) but deferred which label to choose to a clinical reviewer. The 1415 sweep allow-lists the adalimumab and valproate groups until this lands.

## Proof

- Proof: the reviewer's approved rule in `sdlc/records/`; saved-reply cases for each listed name; the two allow-list entries removed because the sweep agrees.

## Starts from

- Starts from: `crates/biomcp-query/src/drug/label_choice.rs`, the 1414 record and cases.
