# 1758 — A new or longer hand-kept list is refused without an approval

Status: COMPLETE.
Landed: 0c40ad83e6300411962c6068d8551f2daa4b877b

Milestone: 1.1
Reader: no, because it changes no answer; the check's own planted tests prove it.

Worth: A, because a rule that the check contradicts is broken at once.
Files: `crates/biomcp/tests/ratchets/word_lists.rs` and `word_lists.txt`, their planted tests, `sdlc/decisions/does-biomcp-guess-meaning-from-text.md`

## Outcome

`make ratchets` refuses a new list of words, names or spellings, and a longer one, unless its line names an approval of the project owner.

## Problem

AGENTS.md says since January 2, 2027 that every entity and its names come from the original source. The check still lets a new list in when its line has a source, a date and two sentences. 63 lines wait for a ticket that was closed the same day.

## Change

- `word_lists.txt` has four parts. **Approved**: what it does, what breaks without it, why no source can do it, the day of the approval, how many entries it has. Three exceptions stand there today, approved by the project owner on January 2, 2027: the words placebo and sham; the six spellings of an exon deletion or insertion; and cBioPortal's 19 restricted studies with the record of the studies read, which grows only through `scripts/cbioportal_studies.py`. A longer one is refused. **Copies**: a publisher's own file, whole, with its address, its day and the script that fetches it; a reply says its age. **A publisher's words or a standard**: whose they are. **Leaving**: what it decides and how many entries it has; the number of lines and the entries of each only fall.
- The line "goes with ticket 1739" and "after 1.1" go; a leaving line needs no date or ticket.
- The refusal says what to do: join the source, or ask for an approval. It doesn't explain how to add a line.
- A new line under "a publisher's words" can't be told from a typed list by a program: the refusal and the decision page say that the reviewer checks it against the publisher's page.
- No other list is added to Approved here. The 24 English words that recognise a garbled PDF are leaving.

## Proof

- Planted: a new list fails; a list one entry longer fails; an approved line without a day or a reason fails; a copy without its script fails; a shorter list with its old number fails until the number falls.
- Every list that stands today passes under its right part, and the count of each part is in the handover.

## Where this stands

Done. `word_lists.txt` holds 4 approved lines, 2 copies, 66 lines under a publisher's words and 113 leaving. 77 of the 113 have a number; the other 36 are rules without a list, or lists too short for the check to see, and say "not counted".

- An approved line counts every text in its function, so the two words, and the six spellings with their 17 texts, can't get one more. The record of cBioPortal studies read held 556 studies on the day of the approval; the file's other four lines are notes. It passes only when it still has the heading that its script writes, with the right number.
- Copies are the two files that a script remakes and whose reply says their age: FDA's safety communications and the Purple Book. A person still downloads the Purple Book's file. No script makes the two files of safety signals or the withdrawn approvals, so they are leaving. So are openFDA's label headings, whose age no reply says.
- The register can't know what its own numbers were before. A raised number, and a longer list under a publisher's words, are the reviewer's to see.
