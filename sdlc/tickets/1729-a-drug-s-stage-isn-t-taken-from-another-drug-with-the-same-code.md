# 1729 — A drug's stage isn't taken from another drug with the same code

Status: COMPLETE.
Landed: 404e59110d050a17c5c5a2e41458d4eeb53f1847

Milestone: 1.1

## Outcome

`search trial --drug-stages NAME` doesn't take another company's drug for the asked one because both have the same code.

## Problem

NCI's Thesaurus gives a drug's codes, and the call searches them. A code can stand for two drugs. Asked for ZD0101, whose other name is `CM 101`, the call answers Phase 2 with NCT04595825. That trial tests Scipher Medicine's CM-101, an antibody against CCL24, a different drug. Nothing in the reply says that only a code matched. `CTX001` is the code of exagamglogene autotemcel (Casgevy) and of drugs of Cajal Therapeutics (NCT07577817, NCT07901933) and Complement Therapeutics (NCT07392255): there the phase is right, but the number of trials holds theirs.

Comparing the code as a whole, as the call does, isn't enough. It rightly refuses `IMM01-STEM` and `SwabCap SC003 2000`, but not an equal code.

## The rule

**A trial that names a drug only by a code counts when its sponsor proves it:** its lead sponsor or a collaborator also stands on a trial that names the drug itself.

- A code is what NCI's Thesaurus types as a code name. The same letters and digits in another spelling are the same code; every other name in the entry is a name.
- A trial names the drug itself when it carries the name asked for or any other of its names that isn't a code. So a caller who asks for a code gets that code's trials as today.
- `highest_phase`, the trial shown and `trials` come from the trials that name the drug and those that are proven.
- The others aren't dropped. The row says how many trials name only the code, and which code.
- When no trial names the drug itself, nothing can be proved. The row then shows the best trial of the code, as today, and says beside it that only the code names it and that a code can stand for another drug.
- No list of codes or of companies, and no further request: names, sponsors and collaborators stand in the replies that are read anyway.

## Proof

- ZD0101: the row says that only `CM 101` names its trials. Casgevy: Phase 3 as today, and the three trials of the other two companies aren't in `trials`.
- Right today and still right: tamrintamab pamozirine (Phase 1, NCT02539719, only by its code `SC-003`), garsorasib (Phase 3, NCT06300177), zoldonrasib (Phase 3, NCT07777822), timdarpacept (Phase 3, NCT06647862), rusfertide, and `JNJ-77242113` asked by its code.
- The 48 names of the review of 1706, before and after: each changed row is looked at, and no right phase is lost.

## Where this stands

- Looked first: the lead sponsor is in the replies that the call reads already, the collaborators aren't. The same request now asks for them too; there is no other request. NCI's reply already had the type of each name.
- Done: `named_only_by`, `trials_only_by_code` and `left_out_codes` on the row, `codes_note` once in the reply. `trials_only_by_code` counts the trials that test the drug, or may, if the code is its own. All names that the caller types count as the drug's own, also codes after `|`.
- Measured on 2026-12-31, 67 names, before and after: 19 rows changed or say that only a code names the drug. No phase changed. The trial shown changed once: pidilizumab, NCT00532259 for NCT01435369, both Phase 2 and both right. Five are left out: CARsgen's CAR-T `CT011` (NCT06560827), another drug that was never in `trials`, and the four that left `trials`, all right, among them Medivation's. Seven remain, all right.
- The price: right trials leave `trials` when their sponsor has no trial under the name. Garsorasib goes from 10 to 3, because its developer InventisBio registers only `D-1553`.
- Still possible: a sponsor can prove a wrong trial. Genzyme's gene therapy with the viral protein VP16 (NCT00117650) passes for etoposide, since Genzyme also stands on trials that name etoposide. Its arms don't settle that it tests the drug, so it isn't in `trials` and no row showed it.
- Not proved: a filter such as `--phase` can hide the trials that name the drug; the row then says that only the code does.
