# 1734 — A target's drug list says which drugs it can't hold

Status: COMPLETE.
Landed: 8d5b18ebb70dca7c8185e52a7967701db69b218d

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

## Where this stands

- Every page of `--intervention TARGET --drugs` says once that drugs whose trials don't name the target can be missing, and offers `search drug --target` for each name typed, also around an OR. `--gene` builds its call with the same function. With the thesaurus off, only the sentence stands. A search without `--intervention` says nothing.
- A typed name with a dot matches where a trial writes the dot. Live on 2026-12-31, NaV1.8 went from 0 to 3 rows with words, CLDN18.2 from 0 to 3 on its first page, and KRAS p.G12C from 0 to 1.
- **LM-302 Injection (NCT07385703) still has no words.** The dot isn't its only obstacle: its description opens with "The LM-302 injection", and the word reader takes a sentence only from the drug's name on. That reader is to be replaced, so it stays as it is.
- The offered call has no drug for TL1A and NaV1.8 and says so. For CGRP it is partial and names two genes to choose from.
- A page holds two or three drugs fewer, to make room for the sentence and the call. The live lists of KRAS (6 pages) and EGFR (22 pages) hold every drug once, at most 17,485 characters a page.
