# 1749 — A Drugs@FDA search finds a drug however its name is capitalized

Status: OPEN.

Milestone: 1.0.5
Reader: yes, because a generic that FDA approved reads as one that doesn't exist.

Worth: S, a wrong answer in the released version for names people type every day.
Files: `crates/biomcp-adapters/src/drugsfda/search.rs`, cases. On main and on the 1.0 line.

## Outcome

A Drugs@FDA search finds the same applications whether a name is typed in capitals or not.

## Problem

The first of three queries asks openFDA for the exact name (`.exact`), as it was typed. That field heeds capitals, and FDA prints its names in capitals: of 113,046 names in its file 45 aren't. A typed "paclitaxel" matches nothing there, but another of the drug's names, "TAXOL", does. The search stops at the first query that finds something. Read on December 31, 2026, in 1.0.4:

| Typed | Finds | In capitals, and FDA's own count |
|---|---|---|
| paclitaxel | 2, `complete` | 25 |
| tacrolimus | 3 | 26 |
| prednisolone | 8 | 55, and one more by another name |
| potassium chloride | 1 | 289 |
| calcium carbonate | 352, with leucovorin and atorvastatin | 4 |

Where no name matches exactly, the second query takes single words, which is how calcium carbonate gets the 352.

## Change

- The exact query asks for each name in capitals as well as typed, and finds the 45 names that FDA prints otherwise too.
- Nothing else about the three steps changes.

## Proof

- A whole source: every ingredient and brand of FDA's own file (`drug-drugsfda`), typed in small letters. The search's query, run over that file by a program, finds every application whose ingredient or brand is exactly that name. Counts before and after in the handover. Start from FDA's rows.
- The five above, live, and as cases: red before the change.
- 60 brands and combinations before and after: none loses an application that carries its name.
