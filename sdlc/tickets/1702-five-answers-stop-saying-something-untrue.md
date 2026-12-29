# 1702 — Five answers stop saying something untrue

Status: COMPLETE.
Landed: 33d8e9245f400cc5f835c36ac390acf87758839c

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

## Where this stands

All five cases from the landing report passed. The follow-up used only recorded replies and the existing local test servers.

The run on main through `0fe6f5b627` exited 0. All seven case filters passed, with 68 adverse-event, 41 source-data-age, 174 trial, 15 markdown-view, 201 article, 35 label-history and 3 drugsfda executions. Some filters overlap. Formatting, workspace Clippy and the eight active ratchets passed. All 181 generated reference files matched the build.

1. FAERS and MAUDE skip the newest-receipt lookup when the requested end is at least a calendar year before the publisher date. An undated request still makes no check. Open-ended and more recent searches still check. The two synthetic FAERS servers in `faers_names.rs` and `faers_search.rs` originally dated their data September 1, 2024, before the requested end of December 31. The historical selectors now use the recorded October 28, 2026 release date. Their assertions, including the request count for the two pages, are unchanged.
2. The open-ended December FAERS search and subsequent undated empty search in `empty_openfda.rs` make four requests. The two searches, the reported-product count and the newest-receipt lookup account for all four. The two dated zeros in that case lack a readable receipt and are partial. The separate publisher-date warning remains when the requested start follows publication.
3. The second example still uses the September 1, 2024 release and asks through December 31. Its recording has no newest receipt. The necessary warning “The newest receipt date could not be read. How far the data extend into the requested range is unknown.” brings the reply to 2,102 bytes. The limit increases from 2,036 to 2,200 bytes including the newline, with 2,199 for the JSON and 550 estimated tokens.
4. Without a separate gene, the combined phrase again uses the 1.0.3 registry request. The KRAS G12C markdown case keeps its original recording. For BRAF V600E the reply lists only the phrase actually searched and explains how to search the other spellings and codons with a separate gene. No registry reply was re-recorded.

### Earlier review

The review found that repeating the gene lost trials, dated safety results could hide missing days and skipped sources could claim a search.
The corrections remove the repeated gene before variant expansion, the use of the publication date as a receipt boundary and search claims for skipped sources.
All 22 focused cases passed after the review corrections. The five added review cases failed against the installed 1.0.3 executable. Its repeated-gene request missed the separate-gene recording. The other four differed in their notices. The original eight regressions had already failed on 1.0.3.

Formatting and workspace Clippy passed. The changed crates passed their unit tests. The query tests passed using a physical temporary directory for the replay cache. The checked-in adverse event schema now matches the two revised descriptions. No reply field was removed, renamed or retyped. When every requested month falls after the newest receipt, the optional table is omitted and the notice names the omitted month. This respects the existing rule against empty lists.

The 22 passing cases cover seven FDA report searches and tables, four article searches, four PubTator replies, two label histories and five trial searches. The four focused adapter checks passed separately for FAERS, MAUDE, PubTator and refused article documents. The documentation check passed with a Git snapshot of the synchronized source files. All eight active ratchets passed, with 52 self-proofs ignored by default. The receipt error is listed as an adapter result. No gate was loosened. The branch includes main through `4a0c418aec` and has not landed.

### Review corrections

- ClinicalTrials.gov returned 589 trials for `--variant "BRAF V600E"` alone. Adding `--gene BRAF` had reduced that to 317. The separate form `--gene BRAF --variant V600E` gave 511. Both paired forms now generate the same search including V600 and V600X. A direct request for that expression returned 511 on December 28. The revised executable returned 511 for both paired forms, with the same first-page trial IDs and both codons. The November 12 replay has 508 trials for the same expression. The repeated-gene case uses that recording alongside the separate-gene case.
- For open-ended and recent searches FAERS and MAUDE use one rule in `adverse_event/coverage.rs`. The sorted one-row request must report the same dataset date as the answer. The notice names the requested dates after the newest observed receipt, marks the answer partial and names the omitted periods. An unreadable receipt leaves the reach unknown and makes a zero partial. Undated searches make no extra request. The newest receipt does not establish completeness before that date.
- On December 28 openFDA returned 1,193 reports for the exact pembrolizumab search from September 1 through October 28, 2026. Of these, 573 named the product directly. The October daily count returned no matches. The October 28 release's newest receipt was September 30. The cases check October 1–28 in the notice and the omission of October from the monthly table. The MAUDE case withholds the newest-receipt reply from the recorded insulin pump search to check the unknown reach of its zero.
- Skipped article sources no longer claim searches for drug names. Trial spelling notices require a registry answer. The disabled ClinicalTrials.gov case is in the branch. The recorded PubMed search for sotorasib with Semantic Scholar disabled confirms that the skipped source has no search notice.
- The one new Semantic Scholar request for sotorasib returned HTTP 429. The merged-total case still uses synthetic paper identities and overlap. The older explicit article page marker and the hypothetical malformed PubTator identity were left alone as agreed.

## Earlier verification

The installed 1.0.3 executable failed all eight regression cases in the repository runner (exit 101). All 16 focused cases passed on the branch (exit 0), including both PubTator failures, the successful export and HTTP 500 control, both DailyMed listings, both article windows and complete name counts, FAERS and MAUDE plus their previous coverage and date controls, and the combined variant, separate gene and bare variant searches. Formatting and Clippy on the three changed libraries passed. An earlier direct replay helper returned local errors during cache setup, so only the repository runner supplied the comparison.

`make docs-check` exited 2 at `published_help_routes_exist`. The quick checkout uses an empty placeholder commit. The test reads the command index from Git at HEAD (`grammar/reference.rs:558`). The actual branch tracks `site/src/content/docs/reference/commands/index.md`. The review rerun used the synchronized source tree for the Git checks. The full suite was outside this focused run.

## Original causes and evidence

1. `pubtator/raw.rs:35` treated “Could not retrieve publications” as an empty export, including for saved replies. Only a successful export can establish a missing document. Both PMID 33123537 and the earlier 43102389 recording offered another section instead of a fresh request before the fix. The old scope case expected that mistake. The new check reports an unavailable source before cache admission. The successful annotation and gene-selector cases still distinguish data from an unsupported request.

2. `drugsfda/history_list.rs:299` built one set URL outside the version loop. Sotorasib SPL v20 and v19 shared the current label link. Each now uses the [DailyMed version parameter](https://dailymed.nlm.nih.gov/dailymed/dailymed-announcements-details.cfm?date=2019-09-19). The Aimovig case used to check only dates and IDs. It now checks both links as well. Current-label links elsewhere still open the current label.

3. `article/sources.rs:210` removed overlapping counts before `article/page.rs:397` could check each window. The combined source now retains a notice if any name was cut off. The default pool key changes so an old answer is rebuilt. Later pages keep the same notice. LitSense already kept its own limit notice. The old merged case covered only complete windows. Semantic Scholar rate-limited the live call. The test uses the recorded MyChem lookup and a reconstruction of the reported 293 distinct papers and lower bound of 1,339. The paper identities, titles and per-name split are synthetic.

4. `status.rs:513` compared the start only with the release date. The earlier tests checked that date, without checking the newest receipt. The first correction checked only zero report pages with a lower bound. The review extended this to all dated answers as described above. The ticket supplied start dates only. The recorded insulin pump search from December 1 found the latest MAUDE receipt on November 30, with the dataset updated December 9. The exact pembrolizumab search from October 1 found the latest FAERS receipt on September 30, with the dataset updated October 28. All dates are in 2026. The probe recordings retain only metadata and receipt dates. VAERS is unchanged.

5. `variant_terms.rs:19` tried the whole phrase as a protein change. The first revision searched four spellings instead of one for BRAF V600E. Both calls returned 589 trials. The follow-up keeps the original expression without a separate gene and uses the existing two-token parser to explain the other spellings. The separate-gene form searches them. Ticket 1682 had no changes to `variant_terms.rs`.

The public scan flagged two registry page cursors after the run. The first-page trial recordings omit those unused cursors, with all other JSON values preserved. The 22-case run includes those cleaned recordings.
