# 1702 — Five answers stop saying something untrue

Status: OPEN.

Milestone: 1.0.4 if it is proved in time, else the next one

## Outcome

Five answers stop saying something untrue. Each has its own cause in one place, and each is a commit of its own.

## Change

1. **PubTator is down, and we say the article isn't in its index.** `get article 33123537 annotations`: its error 400 "Could not retrieve publications" is always read as "not indexed" (pubtator/raw.rs near 35, map.rs near 19). It is `failed` and can be tried again, unless PubTator says that the article is unknown.
2. **Old label versions open today's label.** The rows of `get drug sotorasib label-history` carry one and the same link (drugsfda/history_list.rs near 299). DailyMed opens the version when the link names it.
3. **A Semantic Scholar search hides that it was cut off.** `search article sotorasib --source semantic-scholar` says `truncated: false` with 293 of at least 1,339 (article/sources.rs near 210, page.rs near 397).
4. **Side-effect reports: 0 for days that the source doesn't hold yet.** MAUDE from December 1 and FAERS from October 1, 2026 answer `complete`, 0, because the day of the last update stands in for the last day covered (status.rs near 513). Say up to which day there are reports.
5. **"BioMCP knows no other spellings for it"** for `variant "BRAF V600E"` in a trial search, while it knows them when the gene has its own field (variant_terms.rs near 19).

## Proof

Each example above as a case from a recorded reply, red before.
