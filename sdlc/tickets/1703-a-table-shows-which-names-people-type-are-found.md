# 1703 — A table shows which names people type are found

Status: COMPLETE.
Landed: b545eb665eeae52a87f93cbc6298f8b2563d5df5

Milestone: 1.0.4 for the script and its first table; the mending of what it finds goes by its size

## Outcome

Before each release a table shows whether names that people really type are found at every source that takes them, against the source's own count.

## Why

Four faults of December 2026 have one root: a name is asked in one form, and each source does it in its own way. They were found one by one.

## Change

- A script with a fixed list of 60: brands, ingredients, salts, code names, biologics without their ending, two-drug names, genes with Greek letters and old names, variants by rs number and by protein change, everyday disease names.
- For each name and source: our total, the source's own total, and the reason when they differ. The source is asked slowly, one call at a time.
- It uses the installed program, so it needs no build. It runs before a release, not with each change.
- 1693 (trials by a drug's other names) joins it: one script, one table.

## Not in this ticket

One owner for all forms of a drug's name. Two exist today: `search_names` for trials, articles and side effects, and `with_aliases` for the exact-match lists. Joining them is the next step after 1.0.4, and this table is what makes it safe.

## Proof

With 1.0.3 the table shows the known faults: Coumadin, teclistamab, `sacubitril/valsartan`, rs113993960. With 1.0.4 those rows are right.

## Where this stands

The release table covers 60 names, 28 places and 734 questions. See [the December 28 record](../records/2026-12-28-names-found-1-0-3.md) for Coumadin, teclistamab, `sacubitril/valsartan`, rs113993960 and the 30 extra trials of trastuzumab deruxtecan.

```sh
python3 scripts/name_table.py ask PROGRAM NEW_RUN --like OLD_RUN
python3 scripts/name_table.py compare OLD_RUN NEW_RUN
python3 scripts/name_table.py table NEW_RUN --trials
```

- The run saves its requested questions before the first sync. Repeat the command to resume. Use `--only teclistamab --only purple-book` on both ask and compare for one question. Without a selection compare covers the union. For the original run without a manifest we used the answers for the current 60 names, excluding 131 files for retired names.
- Compare returns 0 for agreement, including matching refusals. It returns 1 for any change in records or numbers, notices, statuses, choices or added fields. It returns 2 for missing questions, one-sided source failures, unsuccessful trial pages or failed counts. Trial pages retain their outcomes, and resuming retries a failed page by restarting its question.
- Row identities only align records. The comparison checks every field and preserves duplicates, order and allele associations. Only the article pool handle, its two clock readings and the matching `--pool` argument vary independently of the answer. The HER2 pair in `scripts/test_same_question_compare.py` shows all four. The previous comparison missed a removed MLL2 choice in 1.43 seconds. The new one named HGNC:15840 and returned 1 in 0.99 seconds.
- `--like` imports only HTTP responses from SQLite. No article pools, evidence, trial snapshots, saved work, indexes, prior BioMCP replies or trial roles cross runs. A changed PMID and planted title in a copy of the HER2 pool disappeared on replay. The rebuilt first hit was 29967253 with the original title and zero requests.
- The original cache lacked the sync downloads. The first new run had to download them. New runs record the downloads for DDInter, HGNC, FDA companion diagnostics, WHO prequalification and EMA. The release rebuilt all seven indexes from recordings with the same source revisions. Empty FAERS results and DailyMed label checks also need recordings to preserve retrieval time and the checks completed before timeout. Uncached requests can still go live.
- Independent counts use saved source numbers or IDs, or are recomputed from source files. Each list row counts once across brand and ingredient matches. Truvada, ketamine and amivantamab show the manual count alongside the original check and current source count. Trial roles are computed from the new extra IDs and registry arms. The narrative corrects two background treatments that arm matching alone misses.

## Proof after review

- The new 1.0.3 baseline took 361 seconds. Repeating with `--like` took 316 seconds. Comparing all 734 questions took 0.75 seconds and returned 0 with zero changed and zero unanswered. The regenerated table matches the corrected December 28 record apart from the date. The original folder is unchanged.
- Recording with an existing cache missed the publisher date in eight empty FDA searches because the program read it from an earlier response. Recording those calls with an empty home preserved the date. All 78 FAERS and label questions then matched, including the DailyMed checks.
- The 15 tests in `scripts/test_same_question_compare.py` passed. The earlier version can be inspected at `a3dd92bba3`. Use this comparison on one release team for a day before making it a required check.

- The planted differences in temporary copies covered missing interactions, a duplicated medicine, a changed reference BLA, reassigned ClinVar assertions, a removed search name, a nested trial status, a lost gene choice, a missing population section, changed source counts and changed trial IDs. All eleven returned 1.
- One rejected source, a deadline on page two, two count timeouts and a missing question each returned 2. The focused tests also cover additions, medicine 947, missing gnomAD data, the slash refusals, changed manual checks, resumption and glecirasib with no extra trials.

## Remaining work

1.0.4 still needs its fixes before its rows can be judged. The table does not ask about FDA response letters, safety communications or withdrawn approvals. The 60 names exclude `cemiplimab`, `mirvetuximab soravtansine`, `lisinopril hydrochlorothiazide`, `ledipasvir/sofosbuvir`, `Glucophage`, rs80357914, rs387906309 and rs2066847. Comparing two programs checks everything returned. Independent source counts alone cannot establish that every product is correct.
