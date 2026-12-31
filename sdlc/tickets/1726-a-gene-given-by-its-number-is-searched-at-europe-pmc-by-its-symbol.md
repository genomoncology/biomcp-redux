# 1726 — A gene given by its number is searched at Europe PMC by its symbol

Status: OPEN.

Milestone: 1.1

## Problem

A gene may be given by its number, and at Europe PMC that number is searched as a word. Measured on December 30, 2026, `search article resistance --gene … --since 2026-12`:

| Gene as given | PubMed | Europe PMC |
|---|---|---|
| `KRAS` | 77 | 319 |
| `HGNC:6407` | 77 | 0 |
| `ENSG00000133703` | 77 | 0 |
| `3845` | 77 | 3, about something else |

All answers say `complete`. The gene is looked up only when PubMed, LitVar or PubTator is asked too (`article/term.rs`), and `europepmc/query.rs` sends what was typed.

## The rule

**A gene given by its number is searched at Europe PMC by its approved symbol, and the reply says so. A gene given as a word is searched as it was typed.** The second half matters: `HER2` finds 385 papers there and `ERBB2` 106, so a word must not be exchanged.

## Proof

- Fails first: the three numbers of KRAS find what `KRAS` finds, with one sentence that names the symbol.
- `HER2`, `ERBB2` and `KRAS` send the same words as today and need no lookup.
- A number that no gene has: refused as at PubMed, never 0 with `complete`.
- If the gene can't be looked up, the reply says that this source wasn't searched.
- The other places that take a gene for a source that reads only words: say for each whether it has the same fault.
