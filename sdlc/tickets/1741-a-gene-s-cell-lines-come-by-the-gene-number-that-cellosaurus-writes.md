# 1741 — A gene's cell lines come by the gene number that Cellosaurus writes

Status: OPEN.

Milestone: 1.1
Reader: yes, because a gene could show another gene's cell lines, or none where there are some.

Worth: A, a wrong answer; its first two rows are worse on main than in 1.0.4.
Files: `cellosaurus/mod.rs`, `crates/biomcp-query/src/cell_line/mod.rs`, their cases. After 1735, which changes how a gene's name is resolved.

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
| `GeneID: 3845` | 0, `complete` | KRAS, as `get gene "GeneID: 3845"` reads it |

## Change

- A gene that HGNC resolves is searched as `var:"HGNC:n"`, however it was typed. Cellosaurus writes `HGNC; HGNC:4065; GAA` into each human variant.
- Cellosaurus names an animal's gene by MGI, RGD or VGNC number. For a typed symbol, lines of other species stay found by the symbol: `OR (var:"SYMBOL" AND NOT ox:"9606")`. A number means the human gene alone.
- The earlier-symbol rule that this makes needless for cell lines goes.
- A gene number is read in the spellings `get gene` reads.
- `--mutation` stays as it is.

## Proof

- The table above, recorded: red before the change.
- KRAS, TP53, KIT, CFTR, HTT, ERBB2, ALK, AR and LDLR lose no line that carries the gene. Tried by hand: KRAS 5,688 now, 5,591 by number and 96 animal lines.
- 100 genes before and after; each line lost is looked at. HGNC switched off or failing never reads as "none".
