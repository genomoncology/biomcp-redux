# 1718 — A withheld abstract says why and where to look

Status: OPEN.

## Problem

Two of ten papers of a trial as an ordinary user came back with a title and `text_withheld: disabled`. Nothing says why, or where the numbers could be found. Asking for `text` gives the card again as `complete`; only `--find` and `fulltext` say `partial`.

## Wanted

- The reply says in plain words why the abstract isn't shown (what the licence or the source allows), and links the page where a person can read it.
- When the paper names a trial number, `next` offers the registry's posted results; when it is about a drug with an FDA label, a search in the label.
- Asking for a text that is withheld is never `complete`, whichever way it is asked.
- What we may show doesn't change.

## Proof

PMC13375530 and 41512237 in all three ways of asking, a paper whose abstract is open, and one withheld paper without a trial number.

Milestone: 1.1.
