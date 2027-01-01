# 1749 — A Drugs@FDA search finds a drug however its name is capitalized

Status: COMPLETE.
Landed: 4103b77e5e0da3eef4786f823328e9ecf098d11b

Milestone: 1.0.5
Reader: yes, because a generic that FDA approved reads as one that doesn't exist.

Worth: S, a wrong answer in the released version for names people type every day.
Files: `drugsfda/search.rs`, drug name resolution and paging (`search_names.rs`, `name_gather.rs`, `widen.rs`, `drugsfda/applications.rs` and the shared caller in `adverse_event/names.rs`), the FDA ingredient probe in `combined.rs`, the previous spelling list and notice, and cases. On main and on the 1.0 line.

## Outcome

A Drugs@FDA search finds the same applications whether a name is typed in capitals or not.

## Problem

Stopping on the first exact hit hides related applications. In 1.0.4 a lowercase search for paclitaxel found two through its other names. Capitalizing every exact name recovered all 25 but cut adalimumab from 11 to one and varenicline from 26 to one. FDA files the others with endings such as ADALIMUMAB-ATTO and additional words such as VARENICLINE TARTRATE. Searching every alias as words also brings unrelated drugs into calcium carbonate.

An exact alias for a combination brand can miss generic applications when FDA uses different punctuation or a different ingredient form. Fioricet fell from 46 to one and Descovy from 13 to three.

## Change

Search the typed name and the resolved generic name as word phrases in product brands and ingredients. Join them with exact matches for the other names, as supplied and in capitals, in one OR query. Give the typed and generic names first claim on the request limit. Keep the openFDA brand and generic fallback after zero product matches.

For a combination established by the name lookup, also accept applications matching all its ingredient phrases. Keep the group inside the same product query, including on later pages. Disclose omitted ingredient groups as partial. Use FDA attestations for typed combinations.

## Proof

The word selector covered 38,967 required pairs for 2,933 lowercase ingredients, including longer forms and four-letter endings. Using FDA product brands as aliases added 24,164 pairs over the 1.0.4 model and lost zero. In the previous 23 live searches, 552 matches appeared and 370 disappeared from the two broad aliases ANHYDROUS and Calcium. Conjugated estrogens and dibasic sodium phosphate still have narrower alias matches.

Across 29,195 FDA applications with products, 2,045 combination brands represent 650 distinct sets using ingredients as filed. The ingredient clause found all 3,606 matching application and set pairs. Of 1,788 extra pairs across 171 sets, 1,127 involved additional ingredients, 655 matched ingredient phrases and six spanned multiple products in one application.

## Where this stands

The query now includes every established ingredient together and keeps that group on later pages. After a name miss, FDA can confirm ingredients separated by a hyphen or semicolon. An unresolved explicit pair gives a partial reply.

Live queries for 62 established combinations matched all 1,885 expected application IDs. The eleven reported brands retained every 1.0.4 application and added 84 matches. The 28 comparison names kept their requests, totals and statuses. The whole-file check covers query matching, not every live lookup. Growth hormone still misses Nutropin because Somatropin is an exact alias, a separate issue.
