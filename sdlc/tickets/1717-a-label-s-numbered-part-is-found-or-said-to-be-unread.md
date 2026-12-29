# 1717 — A label's numbered part is found or said to be unread

Status: OPEN.

## Problem

`get drug Jemperli --section label --source openfda-label --label-section clinical_studies:14.2` answers `complete` and says that the label has no subsection 14.2. The text is there. The same with Opdivo 14.8. Datroway 14.2 and Ziihera 14.1 work. An agent concludes that the trial isn't in the label. Seen on 1.0.3 and in the 1.0.4 candidate, December 29, 2026.

## Wanted

- Find out how the numbers stand in openFDA's text for the labels that fail, and read them.
- When a number stands in the section's text but its bounds can't be told, the reply says that, is `partial`, and offers the call that reads the whole section.
- "Has no subsection" only when the number is nowhere in the section, with the numbers that are there.

## Proof

Jemperli 14.2, Opdivo 14.8, Datroway 14.2, Ziihera 14.1, and every numbered subsection of the clinical studies of 30 cancer labels: each opens with its own text, begins at its own heading and ends before the next.

Milestone: 1.1.
