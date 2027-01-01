# 1753 — A drug's approvals are found under each of its main names

Status: COMPLETE.
Landed: 6ba929603bdf22ecb17e7fafc776cdd3e9a09ee3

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

## Where this stands

Built, with every reply recorded.

- Decided: conjugated estrogens finds 16, as every release since 1.0.0 does; the case expected 13 and now says 16. The three are Cenestin and Enjuvia, whose ingredient FDA names "ESTROGENS, CONJUGATED SYNTHETIC A" and "B". A main name has always been searched as words, so a longer ingredient that is another substance is found too (trastuzumab finds Kadcyla, estradiol finds ethinyl estradiol), and each row states its ingredient. New is that the brand Premarin finds them: 15 instead of 11. Of 57 brands asked, 49 are unchanged, 8 find more, none fewer. Telling another substance from a salt needs a source, such as FDA's substance codes, and is work of its own.
- Live on January 1, 2027, before and after: growth hormone 11 and 12 (Nutropin), isoprenaline 5 and 40, vitamin E 9 and 12. None loses an application. Vitamin E's three more are multivitamin injections with alpha-tocopherol acetate.
- Six recorded replies that no case asks for are gone.
- Of 179 drug-approvals, drug name, combined-ingredients and brand-generic cases, 178 passed before that number was corrected. Formatting, Clippy, the ratchets, the compatibility check and the schema check pass.
- `adverse-event/brand-generic-parity.yaml` alone on a shared machine: 167 and 138 seconds before the change, 85 and 85 after, no watchdog stop.
