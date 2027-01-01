# 1753 — A drug's approvals are found under each of its main names

Status: OPEN.

Milestone: 1.1
Reader: no, because it's the change that stands on the 1.0.5 branch, which a fresh reader reads whole.

Worth: A, approvals missing on main since January 1 (ticket 1749); in no release.
Files: `crates/biomcp-adapters/src/drugsfda/search.rs`, `crates/biomcp-query/src/drug/{name_gather,resolver,search_names}.rs`, a case

## Outcome

`search drug isoprenaline --source drugsfda` finds the approvals that it found in 1.0.4, and so does every drug typed under another of its main names.

## Problem

Since 1749 only the record's own name and the typed name are searched as words, every other name exactly. FDA often extends an ingredient's name. Read on January 1, 2027:

| Asked | 1.0.4 | Main | Right |
|---|---|---|---|
| isoprenaline | 40 | 5 | 40 (isoproterenol hydrochloride) |
| growth hormone | 12 | 11 | 12 (Nutropin, "SOMATROPIN [rDNA origin]") |
| vitamin E | 12 | 9 | 12 |

## Change

- The main names that the sources give the same record, such as DrugBank's Isoprenaline and ChEMBL's ISOPROTERENOL, are searched as words too, as if typed. Synonyms stay exact.
- No list of names.

## Proof

- The rows above, recorded, red before.
- 115 names asked of 1.0.4 and of the change: 107 equal, 5 find more (potassium chloride 1, now 289; prednisolone 8, now 136), and the 10 applications that 1.0.4 alone finds are other drugs (theophylline for aminophylline, prednisolone for hydrocortisone, butenafine for clotrimazole).
