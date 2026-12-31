# 1729 — A drug's stage isn't taken from another drug with the same code

Status: OPEN.

Milestone: 1.1

## Outcome

`search trial --drug-stages NAME` doesn't take another company's drug for the asked one because both have the same code.

## Problem

NCI's Thesaurus gives a drug's codes, and the call searches them. A code can stand for two drugs. Asked for ZD0101, whose other name is `CM 101`, the call answers Phase 2 with NCT04595825. That trial tests Scipher Medicine's CM-101, an antibody against CCL24, a different drug. Nothing in the reply says that only a code matched. `CTX001` is the code of exagamglogene autotemcel (Casgevy) and of drugs of Cajal Therapeutics (NCT07577817, NCT07901933) and Complement Therapeutics (NCT07392255): there the phase is right, but the number of trials holds theirs.

Comparing the code as a whole, as the call does, isn't enough. It rightly refuses `IMM01-STEM` and `SwabCap SC003 2000`, but not an equal code.

## The rule

**A trial that names a drug only by a code counts when its sponsor proves it:** its lead sponsor or a collaborator also stands on a trial that names the drug itself.

- A trial names the drug itself when it carries the name asked for or any other of its names that isn't a code. So a caller who asks for a code gets that code's trials as today.
- `highest_phase`, the trial shown and `trials` come from the trials that name the drug and those that are proven.
- The others aren't dropped. The row says how many trials name only the code, and which code.
- When no trial names the drug itself, nothing can be proved. The row then shows the best trial of the code, as today, and says beside it that only the code names it and that a code can stand for another drug.
- No list of codes or of companies, and no further request: names, sponsors and collaborators stand in the replies that are read anyway.

## Proof

- ZD0101: the row says that only `CM 101` names its trials. Casgevy: Phase 3 as today, and the three trials of the other two companies aren't in `trials`.
- Right today and still right: tamrintamab pamozirine (Phase 1, NCT02539719, only by its code `SC-003`), garsorasib (Phase 3, NCT06300177), zoldonrasib (Phase 3, NCT07777822), timdarpacept (Phase 3, NCT06647862), rusfertide, and `JNJ-77242113` asked by its code.
- The 48 names of the review of 1706, before and after: each changed row is looked at, and no right phase is lost.
