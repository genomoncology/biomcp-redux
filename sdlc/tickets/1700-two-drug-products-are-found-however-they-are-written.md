# 1700 — Two-drug products are found however they are written

Status: OPEN.

Milestone: 1.0.4

## Outcome

A product of two or more drugs is found when somebody writes its ingredients with a slash, a space, "and" or a plus sign, in any order.

## Why

With 1.0.3 `sacubitril/valsartan` answers `complete`, 0 at Drugs@FDA; FDA has 18 applications. The same for `nirmatrelvir ritonavir` (Paxlovid), `ledipasvir/sofosbuvir`, `elexacaftor/tezacaftor/ivacaftor`, `sulfamethoxazole trimethoprim`, `lisinopril hydrochlorothiazide`, `levodopa carbidopa`. Labels fall back to free text: 989 for `sacubitril/valsartan`, with other drugs among the first ten, where FDA has 45. The Purple Book gives 0 for `nivolumab/relatlimab`, WHO's prequalified list 0 for `trimethoprim/sulfamethoxazole`.

## Cause

The typed text goes out as one phrase: drugsfda/search.rs near line 95, who_pq/raw.rs near 36 and 67, purple_book/stored.rs near 75, and the label search. The splitter exists (`split` in crates/biomcp-query/src/drug/resolve/combination.rs), but only `get drug` uses it.

## Change

- One splitter for all four sources. Each source is asked for records that hold every one of the ingredients.
- A slash, plus sign or "and" splits. A space splits only if the whole name finds nothing and each part is an ingredient by itself: `insulin glargine` and `trastuzumab deruxtecan` stay whole.
- Products with a further ingredient are counted apart, so that Trikafta doesn't stand among the products of two.
- The reply says that it looked for all of them together.

## Proof

- Fifteen combinations, each with slash, space, "and" and in reverse order, at Drugs@FDA: the same total as FDA's own count for all ingredients.
- The examples above as cases, red before.
- Ten names of two words that are one drug answer as before.
