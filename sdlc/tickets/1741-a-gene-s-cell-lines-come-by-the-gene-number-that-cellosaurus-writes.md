# 1741 — A gene's cell lines come by the gene number that Cellosaurus writes

Status: COMPLETE.
Landed: 9344b5938558bc7dff336aa5ab59e858d00cf310

Milestone: 1.1
Reader: yes, because a gene could show another gene's cell lines, or none where there are some.

Worth: A, a wrong answer; its first two rows are worse on main than in 1.0.4.
Files: `cellosaurus/mod.rs`, `crates/biomcp-query/src/cell_line/mod.rs`, their cases.

## Outcome

`search cell-line --gene` finds the lines whose variants Cellosaurus ties to that gene, by the HGNC number that Cellosaurus itself writes.

## Problem

The search looks for the gene's symbol anywhere in a line's variation text. Read on December 31, 2026:

| Asked | Answers | Cellosaurus's own gene link |
|---|---|---|
| `HGNC:25911` (TIMCC), `HGNC:28434` (CCNQ) | 0, `complete` (1.0.4: 2 and 1) | 2 and 1, filed under the earlier symbols |
| `HGNC:4065` (GAA) | 188 (1.0.4: 87) | 87; the others are Friedreich ataxia lines with a GAA repeat |
| `GAA`, typed | 188 | 87 human and 1 animal line |
| INS, GC, CA9 | 8, 10, 3 | 1, 0, 0 |
| TBXT, CELP | 11,780 and 22,027: "lists the gene as T", "as CELL", their earlier symbols | 0 |
| `GeneID: 3845` | 0, `complete` | KRAS, as `get gene "GeneID: 3845"` reads it |

Over all 45,633 approved genes and all 37,677 lines with variants, read on December 31, 2026: 1,622 genes have lines of their own by HGNC's number, and none is missing one today. 32 genes show lines that aren't theirs in 1.0.4, 14 by their symbol and 18 by an earlier one, and 28 of the 32 have no line at all.

## Change

- A gene that HGNC resolves is searched as `var:"HGNC:n"`, however it was typed. Cellosaurus writes `HGNC; HGNC:4065; GAA` into each human variant.
- A name also finds variants without an HGNC link by their gene label, regardless of the line's species. A number asks for the HGNC link alone.
- The earlier-symbol rule that this makes needless for cell lines goes.
- A gene number is read in the spellings `get gene` reads.
- `--mutation` stays as it is.

## Proof

- The table above, recorded: red before the change.
- KRAS, TP53, KIT, CFTR, HTT, ERBB2, ALK, AR and LDLR lose no line that carries the gene. Tried by hand: KRAS 5,688 now, 5,591 by number and 96 animal lines.
- 100 genes before and after; each line lost is looked at. HGNC switched off or failing never reads as "none".

## Where this stands

Cellosaurus can mix registries on one line. For names, BioMCP checks the extra symbol hits outside the HGNC ID against each variant’s gene label before paging and counting. Disabled lookups and unrecognized names with no hits now leave the search partial.

The 37,677-line snapshot kept all 96,351 approved HGNC links and 887 other matches, restored seven KDM6A lines and one KRAS line, and lost none. All 100 live name totals agreed, including the 32 affected genes.
