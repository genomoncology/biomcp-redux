# 1687 — Gather the drugs of a target in a few calls

Status: OPEN.

Milestone: 1.1

## Outcome

An agent that is asked "which drugs act on this target, and how far are they?" gathers the answer in a few calls, each fact with its source, and says what it couldn't settle.

## Why

On December 28, 2026, one prompt was run on KRAS, KIT and MET with the released program: 147, 141 and 110 calls, 5 to 6 minutes each. The answers were good. Each named 15 drugs with links; every phase cell checked at the registry held; all 18 KRAS drugs that are approved or in Phase 3 were found, and 69 of 111 by name. The calls went into two things: finding out what a drug acts on, one PubMed or label search per drug, and reading the trials of one drug after another (50 to 76 trial searches).

## What the calls were, and what a script did instead

The same prompt on KRAS, the same day and model, without BioMCP: scripts of its own on the publishers' interfaces took 23 calls and named 74 of 111 drugs; BioMCP took 147 and named 69.

| Asked with BioMCP | Calls | The script |
| --- | --- | --- |
| Trials of one drug | 54 | one call for 95 drugs, each with its code names, one line back per drug: highest phase, whether it stands in an experimental arm, sponsor, conditions |
| Trials of the target, their arms, counts | 29 | one call: 14 searches, all pages, then every distinct drug in them once, with the words around its name that say it acts on RAS |
| Does this drug act on the target: articles | 38 | two calls, by name in the title |
| FDA approvals and labels, one name each | 16 | one call for all names |
| Companion tests | 4 | one page |
| Finding the tools, help | 6 | none |

The difference isn't the sources. The script read thousands of trials and showed the model one line per drug; we show the model the trials. The 147 calls stood in 11 rounds, so fewer calls alone don't make it faster: less text and fewer rounds do.

## Change

1. **Many drugs, one call.** A trial search takes up to 20 drugs, each with the other names that the caller knows; ours are added. One row per drug: the highest phase of a trial that tests it, that trial's ID and link, its status, sponsor and conditions, how many trials there are and how many are open. "Tests it" means that the registry gives the drug to an experimental arm, or that every other arm is a placebo or no treatment: ripretinib (NCT03353753) and sunitinib (NCT00075218) stand as active comparators against a placebo there, and they are the drugs under test. A drug that is only compared with is marked so. If the registry's arms don't settle it, the row says "not settled" and names the trial.
2. **The drugs of a set of trials, one call.** For a trial search, such as the target or one of its mutations, all pages are read, and the reply is the list of distinct drugs instead of the trials: name, other names that the trials state, how many trials, one trial ID, and the trial's own words that tie the drug to the target, if there are any. It takes several searches at once and says how many trials it read, and what it left out if it reached its limit. The agent judges; the program doesn't decide what acts on the target.
3. **Approvals for many drugs, one call.** `drug search` at Drugs@FDA takes up to 20 names: one row each, with the first approval and its link, or "not found" with the link of FDA's own search.
4. **Target to drugs with a source:** the NCI Thesaurus ticket (1684). Pieces 1 to 3 don't wait for it.
5. **A recipe in help and in the skill:** the drugs of the trials and of the target, then trials, approvals and companion tests in batches, then only what isn't settled. The prompt on the site becomes shorter by what the program now does, puts the furthest along first, and shows every drug in Phase 3 or approved instead of stopping at 15.

The replies of one KRAS run stay below 300 KB together; they were about 900 KB.

## Not in this ticket

Charts, ranking, advice, a drug's market. Joining two names into one drug without a source that says so.

## Proof

- The measure, on the middle run of three, for KRAS and one lesser-known target, against web search and against own scripts: more drugs named than the better of the two, at most 40 calls, faster than both, not dearer than web search, every cell with a link, no wrong cell. A goal that is reported as it comes out, missed or not.
- Piece 1 for the 111 hand-checked KRAS drugs: the highest phase agrees, or each difference is explained from the registry.
- Piece 2 for KRAS and its mutations: how many of the 111 are in the list, and how many entries aren't drugs that act on RAS.
- A drug that is only the comparator in a Phase 3 trial doesn't get Phase 3. Fulzerasib is one.
- Ripretinib and sunitinib get Phase 3 from the two trials above. Crizotinib's NCT01154140, whose arms say only "treatment", is "not settled" or settled by the title, and the row says which.
- Time, memory and requests of each call, within the limits of ClinicalTrials.gov and FDA. A call that reads many pages stays within the memory limit of the hosted server.
