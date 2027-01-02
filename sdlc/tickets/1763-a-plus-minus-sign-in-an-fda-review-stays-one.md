# 1763 — A plus-minus sign in an FDA review stays one

Status: OPEN.

Milestone: 1.0.6, then 1.1
Reader: yes, because "13.4 ± 5.0" is given as "13.4 – 5.0", a range that FDA never wrote.

Worth: A. 21 of 97 FDA device reviews drawn by chance show wrong signs, 10 of them a wrong "±" (84 times); all `complete`. Applications of 2003 to 2011. None of 260 trial documents and none of the 156 readable PDFs in our cases, so no check saw it.
Files: `crates/biomcp-adapters/src/pdf/cmap.rs`, `tests/pdf_maps.rs`, a case. 

## Outcome

A sign in a PDF is the one that the file states.

## Problem

These files state their letters: `/Encoding` is a dictionary with `/BaseEncoding /WinAnsiEncoding` and a short list `/Differences`. The list is kept as a separate object and the font only refers to it, which the PDF standard allows. The library (lopdf 0.47.0, `object.rs`, `differences.as_array()?`) doesn't follow the reference, gives up and reads the whole font by Adobe's Standard table. There code B1 is "–", not "±"; "®" becomes "ﬁ", and bullets and "™" vanish.

## Change

- Before the font goes to the library, a reference inside its `/Encoding` dictionary is replaced by what it refers to, in a copy, as `rebuild` in `cmap.rs` already does for maps.
- No table and no list. About 12 lines.

## Proof

Red today, each `complete` and `text`. `get diagnostic NUMBER summary --source fda-pma --section-offset N`:

| Number, N | Today | The page prints |
|---|---|---|
| P060038, 4 | Mean– SD 13.4 – 5.0 | Mean ± SD 13.4 ± 5.0 (p. 11, seen) |
| P110020, 5 | 0.087 – 0.008 | 0.087 ± 0.008 (p. 16, seen) |
| P040013, 3 | Mean–SD 49.4–10.2 | 49.4 ± 10.2 (p. 11, seen) |
| P100034, 8 | Karnofsky score: 81.6–11% | 81.6 ± 11% (p. 27, seen) |
| P110016, 6 | 14.49 – 12.05 | 14.49 ± 12.05 |

- P110016 is by the file's own encoding and a second reader (poppler), not by eye.
- All 97 reviews before and after: only "±", "•", "®", "™", "’" and "·" change, in those 21 files.
- Not in this ticket: a font whose list holds a name that the library doesn't know (`uni00A0`) loses its whole encoding too, and "≥" with it. Seen in 12 manufacturers' labels, which BioMCP doesn't read (Yervoy: 100 "≥" gone), and one journal article, which it can; in no FDA file. The builder looks once at whether the same copy can carry it.

## Where this stands

- What changes: a font whose `/Encoding` dictionary refers to its base or its list as separate objects is read by lopdf from a copy that holds them. Every other font goes the old way.
- What gets deleted: nothing.
- What proves it: two tests in `pdf_maps.rs`, the case `diagnostic/pdf-referred-encoding`, and the whole text of all PDFs before and after.
