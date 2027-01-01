# 1752 — A cell line search reads a mutation however it is written

Status: COMPLETE.
Landed: f90d855bac2073777c05b065a21329bebc1d11a2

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

- A typed protein change, read by the HGVS parser that trial searches already use, is asked in both codes that Cellosaurus writes (`p.Gly12Cys`, `p.G12C`), for `--mutation` and `--protein`. The reply says how it was read. Small letters are tried once in capitals.
- The bare text is asked only when it was typed bare with `--mutation`, as in 1.0.4: `E2A` is also a gene's older name in 25 lines with a fusion, `C228T` a DNA change.
- Where Cellosaurus may write the change another way, the reply is `partial` and says so in one sentence: every frameshift, found or not; a deletion of several residues, duplication, insertion, deletion with insertion, extension or stop that finds nothing; any text that isn't read and finds nothing; and any text with `p.` that isn't read.
- An exchange that finds nothing stays `complete` and says that Cellosaurus counts from the first methionine (histone H3 K27M is p.Lys28Met there).
- An X is asked as typed. On a miss the reply offers the call with `*` for a stop.
- Other text goes as typed, as today: `c.1799T>A` (1,278), `amplification` (143), `Ex19del` (19).
- No list of names, and no second parser.

## Proof

- A whole source: each of the 7,071 changes written short (`F508del`) finds what its long form finds, by the program's own question against Cellosaurus's rows (`cellosaurus-57-variants.txt`); the ones that don't are listed with the reason.
- 40 of them live, from all seven kinds.
- The rows above as recorded cases, red first; `c.1799T>A`, `amplification` and `exon 19 deletion` too.

## Where this stands

Built and waiting for review.

Cellosaurus itself writes a few changes in one-letter code, so KRAS `G12C` finds 109, not 104, and BRAF `V600E` 1,279, not 1,278.

**The whole list.** Each of the 7,127 changes of Cellosaurus 57.0 (the brackets of repeats kept, so more than 7,071) was typed long, short with `p.` and bare, and each exchange with `--protein` too. The program's own question was held against Cellosaurus's rows, and its status read from a stand-in reply with or without a line. 21,462 answers are `complete`; 21,442 equal the count of the rows. None is too low. The 20 others find more:

- `E286K`, in its four forms, finds 10, not 8: two rows write `p.Glu286lys`. The 10 are right.
- 16 typed bare also find lines where the bare text is another name, such as an older number, as in 1.0.4: G34V, C176F, R509*, R479Q (listed twice), R496L, E49K, R390*, E326K (21, not 1), I113T, P215S, V30M, R253*, L302P, F386L, R246H.

**How Cellosaurus writes each kind.** Only frameshifts mix two forms at one residue. Insertions have a second form too, a count (`p.Ala1720_Val1721ins14`), and so have deletions with insertion (`p.Ile329_Asp390delins13`, `p.Arg557_Lys561delArgGluIleAspLysinsGln`). Some stops are written only as a frameshift (`p.Cys1200Terfs`, `p.Asn212fs*1`; 40 changes).

**Left.** At 6 residues a stop is written in both ways (Glu271, Tyr177, Tyr1853, Glu137, Ile129, Tyr315): `E271*` finds its 1 line, `complete`, and not the 2 lines written `p.Glu271fs*1`, which the count above takes for a frameshift. Left for 1.1: a line whose KRAS change and whose G12C are two variants still counts; the reply says so.
