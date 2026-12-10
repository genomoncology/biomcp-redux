# 1450 — Name fallback never searches a bare salt word

Status: OPEN.

## Outcome

A search that expands a drug name into other names never sends a name the search source will read as a different, broader thing. `search article Exkivity` returns the same articles (about 130) whether name expansion finishes or falls back to ChEMBL's names, and never runs a query on a bare salt or ion word such as "succinate".

## Why

Review of ticket 1436 (job m5:160): under parallel load, article search for Exkivity fell back to ChEMBL's names; one of them, "AP-32788 SUCCINATE", was read by PubMed as "succinate" and the reply returned 68,540 articles instead of 130, marked complete. A reply complete for the wrong thing is a bug (Ian, 2026-12-08), and the same question must get the same answer. Separately, a Drugs@FDA search for Pepaxto fails at 20 seconds every time, on main too (m5:168).

## Starts from

- Starts from: the name fallback path in the drug name resolver (`crates/biomcp-query/src/drug/resolve/`) and how each search command (article, trial, adverse event, label, Drugs@FDA) turns resolved names into source queries; how PubMed parses a name with a code and a salt word (quote it as a phrase, or drop the salt form, whichever matches what the source documents); the 1436 findings in `sdlc/tickets/1436-*.md`. Reproduce both through a job first: Exkivity article search with name expansion forced to fall back, and Pepaxto on Drugs@FDA.

## Keeps

- Keeps: every name-lookup deadline and source pace; replies for names whose expansion finishes today; the one-row-per-source shape.

## Proof

- Proof: a saved-reply case where the fallback names include a code-plus-salt name and the article query stays on the drug (fails on main); a sweep of the 71-brand table's ChEMBL fallback names through each search command's query builder showing none reduces to a salt, ion or common word; the Drugs@FDA Pepaxto cause found and fixed or reported plainly in the reply; the fast check; the docs check.
