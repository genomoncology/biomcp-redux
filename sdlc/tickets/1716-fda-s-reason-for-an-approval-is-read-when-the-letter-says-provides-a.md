# 1716 — FDA's reason for an approval is read when the letter says 'provides a'

Status: OPEN.

## Problem

`get drug NAME --section approvals` reports `supplement_purpose` as "No complete supplement-purpose statement could be read" although FDA's letter states it. Seen on 1.0.3 and still so in the 1.0.4 candidate, December 29, 2026:

- Jemperli S-15: "This Prior Approval supplemental biologics license application provides a new indication for Jemperli".
- Tevimbra S-18: "This Prior Approval sBLA provides a new indication for TEVIMBRA".
- Retevmo S-17: "These Prior Approval sNDAs provide for conversion from accelerated approval to traditional approval".

The letters that are read say "provides for". `purpose.rs` in `drug/drugsfda` seems to know only that form. This field answers why a label changed.

## Wanted

- "provides", "provide", "provides for", "provide for" and "propose(s)" after the sentence's own application, singular and plural.
- As today, the sentence is quoted whole and nothing is inferred. A letter for several supplements says which one each purpose belongs to.
- A letter that can't be read keeps its own words, different from a letter that states no purpose.

## Proof

The three letters above, and 40 more letters of 2025 and 2026 read by eye: how many state a purpose, how many we read before and after, none wrong.

Milestone: 1.1.
