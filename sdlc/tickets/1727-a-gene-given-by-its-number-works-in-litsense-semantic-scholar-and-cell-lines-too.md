# 1727 — A gene given by its number works in LitSense, Semantic Scholar and cell lines too

Status: OPEN.

Milestone: 1.1

## Problem

A gene may be given by its number: `HGNC:6407`, `ENSG00000133703` or `3845` for KRAS. 1726 made that work at Europe PMC. Three other searches send the number on as a word and say `complete` (tried December 30, 2026):

| Search | `--gene KRAS` | By number |
|---|---|---|
| `search article --source litsense` | 85 papers about KRAS | `HGNC:6407`: 93 other papers |
| `search article --source semantic-scholar` | 54,386 | `3845`: 723 papers that contain the number |
| `search cell-line` | 5,688 cell lines | `3845`: 0; `HGNC:6407`: 5,591 |

And `search cell-line --gene ENSG00000133703` finds the right lines but explains them wrongly: "ENSG00000133703 is another letter case of the HGNC symbol KRAS".

## The rule

**A gene given by its number is searched by its approved symbol in every search that sends words, and the reply says so.** The same lookup, the same sentence and the same behavior when HGNC can't answer as in 1726. A gene given as a word is sent as typed, without a lookup that isn't made today.

## Proof

- Fails first: the three kinds of number find what `KRAS` finds in each of the three searches.
- Fails first: for `ENSG00000133703` the sentence says that it is Ensembl's number of KRAS, not another letter case.
- A number without a current gene: the source isn't searched and the reply says so; never 0 with `complete`.
- Unchanged to the letter: `KRAS`, `HER2` and `ERBB2` in all three; PubMed, PubTator, LitVar and Europe PMC.
- One test over all searches that take a gene, so that a new source can't send a number on unnoticed.
