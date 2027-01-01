# 1752 — A cell line search reads a mutation however it is written

Status: OPEN.

Milestone: 1.0.5
Reader: yes, because cell lines that carry a change read as none.

Worth: S, a false "none" in the released version for the way most people write a change.
Files: `crates/biomcp-types/src/cell_line/search.rs`, `crates/biomcp-query/src/cell_line/mod.rs`, cases. After 1741, which changed the same files; then on the 1.0 line.

## Outcome

`search cell-line --gene BRAF --mutation V600E` finds the lines that carry the change, however the change is written.

## Problem

Read on December 31, 2026, in 1.0.4. `--mutation` is compared with Cellosaurus's own text, which writes `p.Val600Glu`:

| Asked | Answers | Right |
|---|---|---|
| BRAF `V600E` | 0, `complete` | 1,278 |
| KRAS `G12C` | 0, `complete` | 104 |
| `F508del` | 0, `complete` | 201 |
| `E746_A750del` | 0, `complete` | 123 |

`--protein V600E` finds them, but refuses deletions, insertions and frameshifts.

Cellosaurus 57.0 writes 7,071 different protein changes: 5,047 exchanges of one residue, 1,505 frameshifts, 213 deletions, 62 insertions, 34 deletions with insertion, 15 duplications, and 195 whose form the count didn't sort.

## Change

- When the typed mutation is a protein change by the HGVS parser that trial searches already use, with or without `p.`, in one-letter or three-letter code, the source is asked for its own spelling (`p.Phe508del`) as well as for the typed text. The reply says how the change was read.
- Anything else goes as typed, as today: `c.1799T>A` (1,278), `amplification` (143), `Ex19del` (19).
- A text that isn't read as a change and finds nothing is `partial`, not `complete`, and the reply says that the option takes Cellosaurus's own words.
- No list of names, and no second parser.

## Proof

- A whole source: each of the 7,071 changes written short (`F508del`) finds what its long form finds, by the program's own question against Cellosaurus's rows (`cellosaurus-57-variants.txt`); the ones that don't are listed with the reason.
- 40 of them live, from all seven kinds.
- The rows above as recorded cases, red first; `c.1799T>A`, `amplification` and `exon 19 deletion` too.
