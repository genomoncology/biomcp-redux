# 1715 — A gene search doesn't match the city of a trial

Status: OPEN.

## Problem

`search trial --gene KRAS --phase 3` gives `complete` and a total of 1,023. Among the first ten are a bone graft, a heart failure trial and an RSV antibody.

Cause, measured on December 29, 2026: BioMCP sends `query.term=KRAS`, which searches ClinicalTrials.gov's BasicSearch area. That area includes `LocationCity`, and the registry takes KRAS for the city of Graz: `AREA[LocationCity]KRAS` finds 939 phase 3 trials, the same 939 as with `AREA[LocationCity]"Graz"` added. Without city and facility 84 are left. EXPANSION[None] doesn't help (1,018), nor does COVERAGE[FullMatch] (951).

Phase 3, all / by city / by facility / by neither: KRAS 1,023 / 939 / 0 / 84; PAH 2,412 / 254 / 10 / 2,148; ACE 288 / 1 / 48 / 239; MET 2,652 / 0 / 51 / 2,601; EGFR, BRCA1, NRAS, TP53, CFTR, LDLR, APOE: none by place.

The reply warns trial by trial that KRAS isn't mentioned, but not beside the total.

## Wanted

- A gene, variant or other term that isn't a place never matches by city, facility, country, state or investigator. Trials that match both by place and by text stay. This holds for `--gene`, `--variant`, `--query` and every other route that sends general text, and for counts.
- Somebody who searches a place has the options for places; a `--query` that finds nothing without places but something with them says so and offers the call.
- The number of trials whose returned record doesn't name the gene stands once, beside the total, not only row by row.
- PAH and MET stay wide because other words match. Look at what matches there and say it, or narrow it if there is a clean way.

## Proof

- KRAS phase 3: about 84, and none of the first 60 is there only because of a place.
- The 16 genes above before and after, with every trial that disappears explained by a place.
- `--drugs` (1687) unchanged.

Milestone: 1.1, before the KRAS video.
