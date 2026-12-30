# 1686 — A reply that leaves out asked trials says so first

Status: COMPLETE.
Landed: 718580239f6243101e5f38e83ced20318dc043c9

Milestone: 1.0.4

## Outcome

When somebody asks for 20 trials by ID and one reply holds six, the reply says so first, in words an agent can't overlook, and gives the call for the rest.

## Why

`trial get` with 20 IDs and `section: arms` returns six cards and `"status": "complete"`. The rest is named in `page` (`"returned": 6, "total": 20, "truncated": true`) and in `next`, so nothing is lost. But a careful agent read "complete", took the six for all, and made a report from it on December 28, 2026.

## Change

- A read by ID that leaves out a named ID for lack of room is `partial`, with `incomplete` naming the reason and the IDs still to ask. The `next` call stays as it is.
- The first notice says it in one line: "6 of 20 trials are in this reply; 14 are left. Send the call in next."
- All reads that take several IDs: trials, genes, drugs, proteins, articles. List them in this ticket.
- A search page stays `complete`: it was asked for a page.
- A card in a batch says which parts it left out. Today conditions and interventions are missing without a word. If they fit in a short form, as in a search row, they are in the card.
- A batch with a section keeps each trial's link, why it was stopped, whether it has results, its official title, purpose, study type and summary, or says that it left them out. Today they are missing without a word (`compact_card`, trial/get/page.rs near 142; example: NCT05313009 and NCT03600883 with `arms`).
- Two or more drugs have the first fault too: `sotorasib` and `osimertinib` with `approvals` give one of two and `complete`.
- The help and the examples show the short way for many trials: a search with `fields`, up to 100 rows in one call.

## Not in this ticket

Larger replies. A second call made by itself.

## Proof

- The 20 trials: red before the change. Following `next` until it ends gives each of the 20 once.
- One ID that doesn't exist among 20: named as not found, not as left out.
- A batch that fits is byte for byte what it was, apart from the parts named above.
- Each command in the list has a case.

## Where this stands

Change trial and drug reads to say which requested IDs still need a page, and show short trial lists or name the missing fields.
Delete the silent card rebuild and the rule that lets deferred IDs count as complete.
Prove it with recorded CLI and MCP pages, following all 20 trials, a confirmed miss, fitting batches and an ordinary search.

## Current behavior on main

- ~~Six of 20~~ Running `biomcp get trial NCT07644559 NCT07020221 NCT06040541 NCT06445062 NCT06179160 NCT07522073 NCT07259590 NCT07784374 NCT07232875 NCT07438106 NCT06770452 NCT07240766 NCT07621718 NCT07805954 NCT07023731 NCT06959615 NCT06973564 NCT07483983 NCT07689539 NCT07262567 arms` returned 16 of 20 on the CLI and five with `trial_batch_bytes` set to 16384 (the MCP budget). Both said complete. The original report gave no IDs, so these are the 20 from the recorded trial batch.
- ~~One of two on every surface~~ Running `biomcp get drug sotorasib osimertinib approvals` returned both on the CLI, partial for a supplement purpose. With `drug_batch_bytes` set to 16384 it returned only sotorasib and said complete.
- `biomcp get trial NCT05313009 NCT03600883 arms` returned both but silently trimmed the card fields. The source provided a stop reason for the first and opposite results flags.
- The page calls and counts already work. In `biomcp-query/src/status.rs:366` only an absent batch changes status for deferred inputs. In `trial/get/page.rs:142` rebuilding the card from a short list loses the other fields. The budget cases checked continuation but expected complete and omitted lists.
- Only ClinicalTrials.gov and drug batches defer named IDs (byte budget, or an interrupted drug read). Gene and protein multi-id and article get/abstract-budget already check all inputs, including comma lists, a miss and a shortened abstract. Search pages and pages inside one section do not defer IDs.

Scope includes the shared batch status and notice handling, trial card type and schema, trial and drug cases and typed fresh follow-ups, configuration and trial help examples.

The four focused cases failed on main. The 20-ID walk saw complete with four left, both bounded batch cases lacked the notice pointer, and both trial cards lacked has_results. The card's new optional field also needs the response field inventory in the structure checks. The trial page in help and the worked command in the configuration guide show the short search.

The shared rule now reports partial when trial or drug IDs remain, preserving failed pages. The first source notice gives counts, cause and IDs. The incomplete pointer names that notice alongside any other gaps. Section cards keep the two name lists, URL, stop reason, results flag, study type and purpose. The optional omitted list names trimmed protocol fields. The page walk passed both with 20 hits and with the unchanged NCT01811710 recording substituted for one ID. The search control is trial/row-fields (three of 22, complete). The hosted drug case also returned two of five and needed the same status expectation.

## Review follow-up

Keep the problem and batch pointers together, count cards separately from misses and failures, and describe repeated requests without claiming their records are missing.
Remove the unbounded condition and intervention lists from compact cards. Use the three-name search limit and totals while preserving the array fields.
Replay the refused document, mixed results, repeated inputs and long lists, then compare all 20 cards and the first 16 with the previous version.

In `biomcp/src/incomplete.rs:63` the problem fallback ran only with no gaps, so the new notice hid it. In `biomcp-query/src/status.rs:379` the notice counted every item and printed every deferred input, including repeats. Trials and drugs share this path for CLI and MCP. The budget cases had no refused records or mixed counts. The trial section case even expected four intervention names instead of search's three. The shared limit belongs with TrialHeader and its two callers in ctgov/raw.rs and trial/get/page.rs. Also update docs/cautions.md, site/src/data/envelope.yaml and its generated reference. No matching promise was found in help or skills.

All six regression cases failed before the follow-up and passed after it. The rejected document and page notice now both appear in incomplete. Counts distinguish actual cards, confirmed misses, unread inputs and the remaining requests. Page calls still preserve repetitions. The first notice describes a repeat separately when that ID already appears on the page. Live NCT02465060 had 52 condition names and 42 intervention names before capping. Now each list shows three. The existing card arrays retain their types, with optional conditions_total and interventions_total when shortened.

Using the same recorded 20 IDs in order with arms and trial_batch_bytes set to 262144 for measurement, compact UTF-8 card objects totaled 10,418 bytes on 1.0.3 and 17,056 after the fix. The average grew 331.9 bytes. The first 16 serialized items including a separator byte each grew from 40,597 to 46,057 bytes, 5,097 over the unchanged CLI budget. The default CLI returned 13 of those 16 and a call for the remaining three. The full walk of 20 still returns every ID once.

The broader cases caught four single-trial replies over their byte ceilings by seven to nine bytes. Preparing the card after the section links had moved the full-card call. Restore its earlier position and keep the existing ceilings.
