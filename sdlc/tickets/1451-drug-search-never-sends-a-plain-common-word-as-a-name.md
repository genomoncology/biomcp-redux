# 1451 — Drug search never sends a plain common word as a name

Status: OPEN.

## Outcome

A drug search never sends a name that is a plain common word. `search article warfarin` returns warfarin's articles, not every article containing the word "Choice", whether name expansion finishes or falls back. Finished lookups and fallbacks get the same filter.

## Why

Review of ticket 1450 (job m5:308): warfarin's resolved names include the plain word "Choice", which PubMed matches as written, so `search article warfarin` returns 489,816 articles marked complete, on main and after 1450. A reply complete for the wrong thing is a bug (Ian, 2026-12-08). 1450 kept salt words out of fallback names; this ticket covers common words in any resolved name.

## Starts from

- Starts from: where resolved names become source queries after 1450 (`crates/biomcp-query/src/drug/resolve/` and the per-search query builders); 1450's sweep of 1,159 ChEMBL names in `sdlc/tickets/1450-*.md`; which resolver source supplies "Choice" for warfarin. Reproduce through a job first.

## Keeps

- Keeps: every name-lookup deadline and source pace; replies for drugs whose names hold no common word (imatinib, Gleevec, pembrolizumab, trastuzumab, metformin, osimertinib unchanged); the one-row-per-source shape.

## Proof

- Proof: a saved-reply case for warfarin whose article query no longer carries "Choice" (fails on main); a sweep of the resolved names of the 73-brand probe table plus common generics showing no single common English word reaches a search source, with the filter's word source and size stated; live article totals for warfarin and five unaffected drugs on main and tip; the fast check; the docs check.
