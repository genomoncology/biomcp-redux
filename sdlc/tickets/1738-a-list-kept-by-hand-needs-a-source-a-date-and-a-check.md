# 1738 — A list kept by hand needs a source, a date and a check

Status: COMPLETE.
Landed: 5b212a7c481d60b3a34a38ffebb7f5dd4a35d4cd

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

## Where this stands

- Built: `ratchets/word_lists.rs` finds the lists and `ratchets/word_lists.txt` names them. It has three parts: 7 kept lists with source, date, age and reply; 112 lines that leave, each with its ticket or "after 1.1"; 68 that aren't such lists, each with the reason. No list and no answer changed.
- Proof: all 128 entries of the inventory are still in the program and stand in the register. The check finds 79 of them by itself; most of the rest are rules that hold no list. It flags 138 places, and 56 of these aren't such lists.
- It can't see: a list of fewer than four words, a chain of comparisons, a rule that reads text, words added to a list that already has its line, a second list in a function that has one, or anything in the `biomcp` crate, which holds commands and help. That crate also has a table of US states by hand.
- It adds about 2 seconds to a structure check of 27. `make ratchets` and its planted cases pass.
- The number over the leaving part must match its lines. That it never rises is up to the reviewer: the check reads files and doesn't compare with an earlier commit.
- For the Purple Book the day is when its November list came into the program; the day of the download was never written down.
