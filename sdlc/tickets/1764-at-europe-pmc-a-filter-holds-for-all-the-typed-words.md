# 1764 — At Europe PMC a filter holds for all the typed words

Status: OPEN.

Milestone: 1.0.6, then 1.1
Reader: yes, because an article search can answer 0 and `complete` while papers exist.

Worth: A, wrong in 1.0.4.
Files: `crates/biomcp-adapters/src/europepmc/query.rs`, its cases

## Outcome

At Europe PMC a filter holds for all the typed words, not only for the last one.

## Problem

Typed words that hold OR are joined to the filters without brackets, and Europe PMC binds the filter to the last name alone. Asked on January 2, 2027, in 1.0.4, in 1.0.5 and on main, all `complete`:

| `search article ... --source europepmc` | Today | With the words in brackets, at Europe PMC |
|---|---|---|
| `"HRS-4642 OR HRS-7058" --type trial` | 0 | 13 |
| `"imatinib OR dasatinib" --journal Blood` | 350 | 987 |

A reader of 1744 found it: of 12 searches with OR and a filter, 11 lost papers and 6 answered 0.

## Change

- The typed words stand in brackets when anything else is joined to them: a gene, an author, a journal, an affiliation, dates, a type, open access, or a NOT.
- Words without anything joined to them are sent as today.
- Brackets or quotes that the person typed stay as they are. Typed words whose own brackets or quotes don't close are sent so that they can't swallow the filter; what Europe PMC does with them is measured first.
- The same joining is looked at once in the other word searches (LitSense, Semantic Scholar, PubMed). What is right there stays.

## Proof

- Red first: the two rows above, and lower-case `or`, `NOT`, and words with a gene.
- At least 60 real searches with each filter, before and after, against Europe PMC's own count: without OR no count changes; with OR none falls. Each change is looked up.
