# 1738 — A list kept by hand needs a source, a date and a check

Status: OPEN.

Milestone: 1.1
Reader: no, because it checks our own code and changes no reply.

## Outcome

A new list kept by hand can't come into the program without its source, its date, a check that notices its age, and a reply that says the gap.

## Problem

`sdlc/decisions/does-biomcp-guess-meaning-from-text.md` allows no hand-made lists of terms. An inventory of December 31, 2026 counted 128 lists, rules that read text and special cases. For 119 nobody keeps the entries current. Twenty of them came in on one day, December 29, 2026, past every review. A page alone doesn't stop them.

## Change

- A structure check beside the others in `crates/biomcp/tests/ratchets/` finds constant lists of words and shipped copies of a source. Each must stand in one register file with: what it decides, its source, the day it was read, how its age is noticed, and what a reply says about a word that isn't in it.
- What isn't in the register fails the check. The lists that are there today and will go stay in the register as "goes with TICKET", and that part of the file may only get shorter.
- A publisher's own vocabulary (ClinVar's review statuses, the registry's intervention types), our commands, file headers, months and amino acids aren't lists of this kind. The check tells them apart by where they are used or by a word in the register, not by a second list of exceptions without reasons.
- The decision page names the check.
- `AGENTS.md` gets one short rule: no list kept by hand without the four things above, and the file that enforces it. The later tickets of this work add theirs to it in the same landing: the place that decides a drug name, the way from a target to its drugs, the join by licence number. No old path stays named there.

## Proof

- A planted list of drug words fails; the same list in the register passes; a publisher's vocabulary passes.
- The register holds every entry of the inventory that is still in the program.
