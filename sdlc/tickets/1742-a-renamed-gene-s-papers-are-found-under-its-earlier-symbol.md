# 1742 — A renamed gene's papers are found under its earlier symbol

Status: OPEN.

Milestone: 1.1
Reader: yes, because a renamed gene could read as one without papers.

Worth: B, a "none" that isn't true, for genes renamed lately.
Files: `crates/biomcp-query/src/article/{named,sources,term}.rs`, `gene/number.rs`, their cases. After 1735.

## Outcome

An article search for a renamed gene says which earlier symbol its papers use, and its 0 never stands alone while HGNC lists an earlier symbol.

## Problem

Europe PMC and LitSense search words. For a gene renamed lately they get only the new symbol, which few papers use yet. Read on December 31, 2026:

| Asked | Answers | Under the earlier symbol |
|---|---|---|
| `55266` or `FAABTP`, Europe PMC | 0, `complete` | TMEM19: 173 |
| `55266`, LitSense | 0, `complete` | TMEM19: 60 |

Of 41 renamed genes, 15 gave 0 at Europe PMC although the earlier symbol finds papers. PubMed gives 0 for them too.

A second thing: `6418` is searched as the word SET, which finds 5.9 million papers. The reply says that it searched the symbol, but not that the word means other things.

## Change

- HGNC's previous symbols stand in the reply of a word source, each with its call ready to send, whether the approved symbol found something or not. With 0, the reply says that papers may stand under them.
- They are offered, never searched as the gene's own: TBXT was T, CFD was DF, SPARC was ON, and those words find other papers. A person or an agent can tell from the titles.
- The sentence that says which symbol was searched adds that the source matches the word, and offers the search that goes by the gene's number (PubTator), for every gene alike.

## Proof

- A whole source: every gene that HGNC lists with a previous symbol. Each reply names it, unless it is another gene's symbol today.
- The rows above and five more of the renamed genes, recorded: red before the change.
- KRAS, TP53 and 20 genes that kept their name: the same papers as before, one sentence more at most.
- A previous symbol that is another gene's symbol today isn't offered as this gene's.
