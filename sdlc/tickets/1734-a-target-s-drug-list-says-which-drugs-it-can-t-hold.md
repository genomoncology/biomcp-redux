# 1734 — A target's drug list says which drugs it can't hold

Status: OPEN.

Milestone: 1.1

## Outcome

`search trial --intervention TARGET --drugs` says which drugs its list can't hold, and where to ask for them.

## Problem

`search trial --intervention TL1A --drugs` answers "20 of 20 drugs; last page" and `complete`. Duvakitug (NCT07184996) and afimkibart (NCT07158242), both in Phase 3 against TL1A, aren't in it, because their trials don't write "TL1A". The reply doesn't say that such drugs are missing. `search trial --gene` and `search drug --target` say it.

`CLDN18.2` and `NaV1.8` get no row with a trial's own words, though trials say "an ADC drug targeting CLDN18.2" (NCT07385703): the dot parts the name.

## Change

- One sentence on every page: the list holds the drugs of trials that name the target; drugs whose trials don't name it are missing. With the call that lists the target's drugs, when the thesaurus is on.
- A dot inside a target's name belongs to the name wherever this list compares it.

## Proof

- TL1A and KRAS carry the sentence and the call; the call answers or says that nothing is there.
- CLDN18.2 and NaV1.8 as KRAS G12C.
- Pages stay within 18,000 characters.
