# 1687 — Gather the drugs of a target in a few calls

Status: OPEN.

Milestone: next release

## Outcome

An agent that is asked "which drugs act on this target, and how far are they?" gathers the answer in a few calls, each fact with its source, and says what it couldn't settle.

## Why

On December 28, 2026, one prompt was run on KRAS, KIT and MET with the released program: 147, 141 and 110 calls, 5 to 6 minutes each. The answers were good. Each named 15 drugs with links; every phase cell checked at the registry held; all 18 KRAS drugs that are approved or in Phase 3 were found, and 69 of 111 by name. The calls went into two things: finding out what a drug acts on, one PubMed or label search per drug, and reading the trials of one drug after another (50 to 76 trial searches).

## Change

Two pieces that exist or are on the way, one new, and a recipe. No all-in-one tool.

1. **Target to drugs:** the NCI Thesaurus ticket (1684). It also says, with a source, that a drug acts on the target.
2. **New: many drugs, one call.** A trial search takes up to 20 drugs, each with its other names, and returns one row per drug: the highest phase of a trial that tests it, that trial's ID, status, sponsor and conditions, how many trials there are and how many are open. "Tests it" means that the registry gives the drug to an experimental arm, or that every other arm is a placebo or no treatment: ripretinib (NCT03353753) and sunitinib (NCT00075218) stand as active comparators against a placebo there, and they are the drugs under test. A drug that is only compared with is marked so. If the registry's arms don't settle it, the row says "not settled" and names the trial.
3. **Drugs that only trials know:** the trials of the target whose drugs are none of those in 1. Their interventions are listed with the trial, for the agent to judge. About half of the 111 KRAS drugs come only this way.
4. **A recipe in help and in the skill:** target to drugs, drugs to trials, approvals and companion tests in one batch each, then what isn't settled. The prompt on the site becomes shorter by what the program now does.

## Not in this ticket

Charts, ranking, advice, a drug's market. Joining two names into one drug without a source that says so.

## Proof

- The same prompt and the same three targets, before and after: calls, minutes, drugs found, cells with a link, wrong cells. Aim: at most 40 calls, no fewer drugs found, no wrong cell.
- A drug that is only the comparator in a Phase 3 trial doesn't get Phase 3. Fulzerasib is one.
- Ripretinib and sunitinib get Phase 3 from the two trials above. Crizotinib's NCT01154140, whose arms say only "treatment", is "not settled" or settled by the title, and the row says which.
- Twenty drugs in one call: time, memory, and requests to ClinicalTrials.gov within its limit.
