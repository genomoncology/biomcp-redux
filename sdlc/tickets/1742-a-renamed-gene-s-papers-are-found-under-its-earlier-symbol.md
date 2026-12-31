# 1742 — A renamed gene's papers are found under its earlier symbol

Status: OPEN.

Milestone: 1.1
Reader: yes, because a renamed gene could read as one without papers.

Worth: B, a "none" that isn't true, for genes renamed lately.
Files: `crates/biomcp-query/src/article/{named,sources,term}.rs`, `gene/number.rs`, their cases. After 1735.

## Outcome

An article search for a renamed gene says which earlier symbol its papers use, and never stands at 0 while they are there.

## Problem

Europe PMC and LitSense search words. For a gene renamed lately they get only the new symbol, which few papers use yet. Read on December 31, 2026:

| Asked | Answers | Under the earlier symbol |
|---|---|---|
| `55266` or `FAABTP`, Europe PMC | 0, `complete` | TMEM19: 173 |
| `55266`, LitSense | 0, `complete` | TMEM19: 60 |

Of 41 renamed genes, 15 gave 0 at Europe PMC although the earlier symbol finds papers. PubMed gives 0 for them too.

A second thing: `6418` is searched as the word SET, which finds 5.9 million papers. The reply says that it searched the symbol, but not that the word means other things.

## Change

- Where the approved symbol finds nothing, the word sources are asked for the symbol HGNC lists as the previous one, by the rule that cell lines, pathways and GWAS have (`gene::run_named`), with its sentence. Several previous symbols: each is offered as a call, none is chosen.
- Where it finds something and HGNC lists a previous symbol, the reply names it and offers the call.
- The sentence that says which symbol was searched adds that the source matches the word, and offers the search that goes by the gene's number (PubTator), for every gene alike.

## Proof

- The rows above and five more of the renamed genes, recorded: red before the change.
- KRAS, TP53 and 20 genes that kept their name: the same papers as before, one sentence more at most.
- A previous symbol that is another gene's symbol today is not searched as this gene's.
