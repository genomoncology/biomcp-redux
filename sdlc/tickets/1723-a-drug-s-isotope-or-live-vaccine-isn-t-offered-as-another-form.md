# 1723 — A drug's isotope or live vaccine isn't offered as another form

Status: WITHDRAWN.

Reason: Taken into 1720: the same files, data and proof

Milestone: 1.1.
Worth: B. The replies are `partial` and name the form, but the reader is led to a level that doesn't belong to the question.

## Problem

Found in the review of ticket 1722.

1. `get drug lumefantrine interactions --partner Moviprep` offers `polyethylene glycol (3350)`, which answers `complete`, Moderate. DDInter's record "(3350 with electrolytes)" lists Major and isn't named. The offered call carries an exact name, so the reply it opens doesn't look at the other form.
2. `get drug clozapine interactions --partner "sodium phosphate, monobasic"` was `complete`, 0 in 1.0.3 and is `partial` now, because the radioactive "(p32)" record lists the pair as Major; 144 partners are affected. Inactivated typhoid vaccine shows the live vaccine's Major the same way. A bracket that names another substance (a radioactive isotope, a live or an inactivated vaccine) isn't a form.
3. GaviLyte-G and GaviLyte-C aren't resolved, as in 1.0.3, and the offered calls find nothing.

## Wanted

- A product with PEG 3350 and any electrolytes offers the electrolytes record, or both.
- Isotopes and live against inactivated vaccines are named apart, without a level, the way a different substance is. Decide it by the words in DDInter's own 190 families, read once by hand, not by a general guess.
- GaviLyte-G and -C open what GaviLyte-N opens.

## Proof

The pair proof of 1722 (`pair-proof.py`) again: only the families named here change. The three calls above as cases.
