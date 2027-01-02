# 1760 — Release notes may use ordinary words

Status: OPEN.

Milestone: 1.1
Reader: no, because it changes one release test and nothing that a user gets.

Worth: C. It stopped a landing on January 2, 2027, over a correct sentence.
Files: `release/test_workflow.py`

## Outcome

Release notes may use ordinary words.

## Problem

Since November 7, 2026 (0697) a release test refuses five typed words in the release notes, among them "candidate" and "private". It was meant to keep our release talk ("Candidate source commit", "Private no-op rehearsals") out of the text that the release program adds. That text was rewritten in the same ticket. The test also reads the hand-written notes, where "named beside the candidates" was a correct sentence on ClinVar.

## Change

The word check goes. What the release program adds is fixed text in `release/workflow.py`, which a reviewer reads when it changes. The checks of what the notes must say stay.

## Proof

The release tests pass with a release note that holds the word.
