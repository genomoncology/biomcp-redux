# 1758 — A new or longer hand-kept list is refused without an approval

Status: OPEN.

Milestone: 1.1
Reader: no, because it changes no answer; the check's own planted tests prove it.

Worth: A, because a rule that the check contradicts is broken at once.
Files: `crates/biomcp/tests/ratchets/word_lists.rs` and `word_lists.txt`, their planted tests, `sdlc/decisions/does-biomcp-guess-meaning-from-text.md`

## Outcome

`make ratchets` refuses a new list of words, names or spellings, and a longer one, unless its line names an approval of the project owner.

## Problem

AGENTS.md says since January 2, 2027 that every entity and its names come from the original source. The check still lets a new list in when its line has a source, a date and two sentences. 63 lines wait for a ticket that was closed the same day.

## Change

- `word_lists.txt` has four parts. **Approved**: what it does, what breaks without it, why no source can do it, the day of the approval; empty today. **Copies**: a publisher's own file, whole, with its address, its day and the script that fetches it; a reply says its age. **A publisher's words or a standard**: whose they are. **Leaving**: what it decides and how many entries it has; the number of lines and the entries of each only fall.
- The line "goes with ticket 1739" and "after 1.1" go; a leaving line needs no date or ticket.
- The refusal says what to do: join the source, or ask for an approval. It doesn't explain how to add a line.
- A new line under "a publisher's words" can't be told from a typed list by a program: the refusal and the decision page say that the reviewer checks it against the publisher's page.
- No list is added to Approved here.

## Proof

- Planted: a new list fails; a list one entry longer fails; an approved line without a day or a reason fails; a copy without its script fails; a shorter list with its old number fails until the number falls.
- Every list that stands today passes under its right part, and the count of each part is in the handover.
