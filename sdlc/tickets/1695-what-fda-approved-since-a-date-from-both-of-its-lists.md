# 1695 — What FDA approved since a date, from both of its lists

Status: OPEN.

Milestone: after 1.1

## Outcome

"What has FDA approved since a date?" gives one list from both of FDA's lists, each row with its link to FDA.

## Why

Drugs@FDA holds what CDER approves; gene and cell therapies and vaccines are approved by CBER and stand in the Purple Book. On December 28, 2026, Drugs@FDA gave 140 applications since January 1, 2026, and Tudriqev, approved on August 6, 2026, wasn't among them. The Purple Book has it but takes no date.

## Change

- `drug search` with `approved_from` and no source asks both and joins them by application number.
- Brand-new drugs, new forms of known ones, and copies of biologics are told apart by FDA's own words: the submission class in Drugs@FDA, the licence type 351(a) or 351(k) in the Purple Book.
- What each one treats, from its label, word for word.
- The date of the Purple Book's packed copy is in the reply: approvals after it are missing, and the reply says so.

## From a full run on the approvals of 2026, with 1.0.3

70 new medicines, checked against FDA's pages. What was hard or wrong and belongs here:

- No filter for the submission class, so Type 1 had to be sorted out of 140 rows by the agent. The summary counted 48 new molecular entities and 33 biologics, and 13 stand in both: the number of new drugs was 61.
- The company is today's holder: Rigel for Veppanu, where the letter says Arvinas. The reply doesn't say so.
- An application without a name in the publisher's data (NDA220415, Juvmo): the letter has it.
- The publisher lags FDA's page by days (Lohypto, December 18). The day of the data is in the reply; it belongs at the top.
- Trials have no order by start date, so the first trial of a drug means reading all.
- Approval letters whose first page is an image give text from page 2 on without a word.
- Search rows of labels without the drug's name (Awiqli, Tregzi).

## Proof

- January 1 to the date of the copy, 2026, against CBER's own page of 2026 approvals and CDER's list of new drugs: every one found or named as missing, with the reason.
- An application in both lists appears once.
