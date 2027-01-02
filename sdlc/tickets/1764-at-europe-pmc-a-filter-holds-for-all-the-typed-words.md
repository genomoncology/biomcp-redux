# 1764 — At Europe PMC a filter holds for all the typed words

Status: OPEN.

Milestone: 1.0.6, then 1.1
Reader: yes, because an article search can answer 0 and `complete` while papers exist.

Worth: A, wrong in 1.0.4.
Files: `crates/biomcp-types/src/query/article_joined.rs`, `query.rs` of Europe PMC and PubMed, `search.rs` of PubTator, a case

## Outcome

At Europe PMC a filter, and at Europe PMC, PubMed and PubTator a gene or another word option, holds for all the typed words, not only for the one beside it.

## Problem

Typed words that hold OR are joined to the filters without brackets, and Europe PMC binds the filter to the last name alone. Asked on January 2, 2027, in 1.0.4, in 1.0.5 and on main, all `complete`:

| `search article ... --source europepmc` | Today | With the words in brackets, at Europe PMC |
|---|---|---|
| `"HRS-4642 OR HRS-7058" --type trial` | 0 | 3 (13 without the quotes that BioMCP puts around a name with a hyphen) |
| `"imatinib OR dasatinib" --journal Blood` | 350 | 987 |

A reader of 1744 found it: of 12 searches with OR and a filter, 11 lost papers and 6 answered 0.

## Measured at the sources

January 2, 2027, each count asked of the source itself:

- **Europe PMC** binds a filter or a gene to the nearest word, with `or` as with `OR`. NOT needs no brackets. Without OR, brackets change no count.
- **Europe PMC, a sign that doesn't close:** the whole query is then read as plain words, filters included. `imatinib "dasatinib` with `--type trial` finds 0 of 603, and with `--since 2015` 1,724 of 17,806. Brackets around it don't help.
- **PubMed** reads from left to right, so its filters, which stand last, are right. A gene stands first: `KIT AND imatinib OR dasatinib` finds 9,129, in brackets 3,410. So does a text beside another word option: `vemurafenib OR dabrafenib` with `--disease melanoma` finds 4,159, in brackets 3,198. It ignores a sign that doesn't close.
- **PubTator** has the gene fault too: 1,471,724 against 17,398.
- **LitSense** ranks sentences by meaning and **Semantic Scholar** documents no operators. Both stay.

## Change

- A typed text that holds OR or NOT, in any case, stands in brackets when a gene, a filter or another word option is joined to it.
- Beside anything joined, a quote, round bracket or final backslash without a partner is left out, as Europe PMC does itself when nothing is joined. The reply's `term` shows what was sent.
- Every other text is sent as today. Brackets around it change no count, but they reorder some pages, and they make Europe PMC lose the filter after a final `!` or `-`.
- Not in this ticket: other signs that Europe PMC can't read also turn its filters into words, such as `[18F]FDG`, `BCR::ABL1`, `KRAS^G12C` and `and/or` with `--since`.

## Proof

- Red first: the two rows above, and lower-case `or`, `NOT`, and words with a gene.
- At least 60 real searches with each filter, before and after, against Europe PMC's own count: without OR no count changes; with OR none falls. Each change is looked up.
