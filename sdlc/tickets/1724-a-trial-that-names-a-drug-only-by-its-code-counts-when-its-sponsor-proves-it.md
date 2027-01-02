# 1724 — A trial that names a drug only by its code counts when its sponsor proves it

Status: OPEN.

Milestone: later. Taken out of 1.1 on January 2, 2027.
Reader: yes, because a shared code can give a drug another drug's trials.

## Problem

New drugs are registered under a code before they have a name. A search for icotrokinra finds 4 trials; 13 more name only `JNJ-77242113` or `PN-235`. NCI's Thesaurus and the registry's own trials know these codes. But a short code also stands for other things: `IMM-01`, timdarpacept's code, also finds a cell therapy for muscle loss (`IMM01-STEM`, NCT05211986), and `SC-003` finds a disinfecting cap (NCT01301300). A list of shared codes can't be proved complete: 5,902 codes had been searched for one, and a review still found three that brought wrong trials.

## The rule

**A trial that names a drug only by its code counts when its sponsor proves it:** the lead sponsor or a collaborator also stands on a trial that names the drug itself.

- Codes come from the NCI Thesaurus and, where at least two trials state them, from the registry. A code has at least five letters and digits, one a letter and one a digit, and is searched only where a trial names a treatment.
- **Trials that only the code names, without that proof, aren't in the list or the total.** The reply says how many there are, by which code, that the code may stand for something else, and offers the call that lists them. Never `complete` without that sentence.
- When no trial names the drug itself, nothing is proved: the reply has the sentence and the call.
- The registry does the counting: the names, or a code together with one of those sponsors. So the total is right and pages work.
- No list of exceptions. If NCI doesn't answer in four seconds, the search goes on without codes and says so.

## Measured on December 30, 2026

20 drugs, one request at a time: 53 trials added, each looked at, none wrong; 35 unproven, of which 16 are about something else and 19 would have been right, mostly because a company's name is written in two ways (`Janssen Pharmaceutical K.K.`, `Janssen Research & Development, LLC`). Garsorasib is the worst case: 1 proven, 10 not.

## Proof

- A whole source: every company code that the NCI Thesaurus states. No code that two drugs share gives one of them the other's trials.
- Cases that fail first: icotrokinra and zoldonrasib find more trials; timdarpacept finds 6 and none of the four of `IMM01-STEM`; tamrintamab pamozirine and ZD0101 find none and say what the code finds.
- The 190 drugs measured before, again: every added trial names the drug or its code as a treatment and has the sponsor's proof; no drug loses a trial.
- 50 old generics: the same words go to the registry as today, the same reply.
- Time: the middle of 40 searches, before and after.

## Look first

The code written for this before, with NCI's names and the registry's own, is saved with the project manager as a bundle. Look whether sponsors written in two ways can be joined by something that the registry states itself; build no table of companies.
