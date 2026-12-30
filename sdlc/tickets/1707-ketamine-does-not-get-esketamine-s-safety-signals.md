# 1707 — Ketamine does not get esketamine's safety signals

Status: COMPLETE.
Landed: 400cf854a8c44c3d0353a0f3cf1d982d7280ad97

Milestone: 1.0.4

## Outcome

A search of FDA's safety signals and of its other small lists finds the asked drug and no other drug whose name contains it.

## Why

With 1.0.3 `search drug ketamine --source fda-safety-signals` answers `complete` with two reports, and both are about Spravato, which is esketamine. FDA names esketamine in both. Another drug's safety report is a wrong answer.

`filgrastim` has the same fault: five signals, four about pegfilgrastim and one about tbo-filgrastim.

## Cause

`matches` in crates/biomcp-query/src/drug/fda_list.rs looks for the text anywhere in a cell. Two lists share it.

## Change

- A name matches as a whole word or as several whole words in a row, not inside a word. A plural or possessive of the same word still matches in free text.
- Look through both packed lists for what people reach today with a part of a word, and say in this ticket what is lost.

## Proof

- `ketamine` gives 0 and `esketamine` 2, `filgrastim` 0 and `pegfilgrastim` 4, red before. `tbo-filgrastim` is another product, and its report doesn't count for `filgrastim`.
- Every drug that the two lists name, asked by its own name: found, before and after.

## Where this stands

Match whole names and phrases in signals and withdrawals, keeping plurals, possessives, salts and product suffixes.
Remove the unrestricted substring check in `crates/biomcp-query/src/drug/fda_list.rs:39`, which lets letters inside another drug count as a hit.
Prove the counts with new cases in `tests/cases/drug/` against the shipped FDA replies and check each packed product by its own wording before and after.

The earlier seed case checks ocrelizumab and a quarter. Neither separates a name from a longer one. The installed CLI returned 2, 2, 5, 4 and 1 for ketamine, esketamine, filgrastim, pegfilgrastim and tbo-filgrastim. The last row actually says “Granix (tbo-filgrastime)”. Soma returned Marqibo in withdrawals.

### Inventory before changing the match

I compared product words from both packed tables and the drug names in `sdlc/records/1409/drug-names.txt` with the searchable cells, including follow-up text. I counted a row as lost only if it had no independent occurrence of the name. These are drug searches, excluding arbitrary fragments, units and pieces of brand names.

- Wrong ingredient in signals (query → longer word): aprepitant → fosaprepitant, atropine → homatropine, chloroquine → hydroxychloroquine, epinephrine → norepinephrine, ethanol → methanol, filgrastim → pegfilgrastim and tbo-filgrastime, fluoride → hexafluoride, glucose → fludeoxyglucose, glycerin → nitroglycerin, iron → spironolactone, ketamine → esketamine, lansoprazole → dexlansoprazole, morphine → apomorphine, naltrexone → methylnaltrexone, omeprazole magnesium → esomeprazole magnesium, phenol → mycophenolate and mycophenolic, prednisolone (including acetate) → methylprednisolone, progesterone → medroxyprogesterone, sirolimus → temsirolimus, urea → hydroxyurea and sulfonylurea. The hyphen in ado-trastuzumab and ziv-aflibercept preserves searches for trastuzumab and aflibercept.
- Wrong brand or unrelated text in signals: Actos → Bactoshield, Alli → gallium, Factive → tumefactive, insulin → hyperinsulinemia, iron → Elmiron, Onfi → configuration, Ovide → provide/provided/provider/providers, Ranexa → tranexamic, Soma → somatostatin, Somatuline, somatropin, lonapegsomatropin, somapacitan and somatrogon, Toprol → metoprolol without the brand, vitamin D → vitamin deficiency. In withdrawals Soma → liposomal is the spurious drug hit. Free text also loses fragments such as carcinoma in adenocarcinoma and therapy in chemotherapy.
- Keep the exact drug when the row names both (for example acyclovir and valacyclovir, albuterol and levalbuterol, citalopram and escitalopram). Keep ordinary plurals (insulins, fluoroquinolones, inhibitors, tumors), possessives (dabigatran’s, Fournier's and Fournier’s), hyphenated forms (pegfilgrastim-cbqv and -jmdb, lithium-containing), and salts (metformin hydrochloride, morphine sulfate). A salt word embedded in another word, such as chloride in hydrochloride or sodium in disodium, is not a standalone name.
- Keep two packed spellings as printed and searchable by the drug: Granix has tbo-filgrastime and Zecuity has sumatriptaniontophoretic. The extra letter and missing space would otherwise lose valid rows.

### Result

The shared matcher now checks both ends of each occurrence, keeping tbo- attached to its ingredient. The notice uses existing request guidance and leaves the page and schema unchanged. The original cases failed with two ketamine rows and one Soma row. With the recorded index available, ketamine and filgrastim now have confirmed zero counts. With the index unavailable, the branch reports partial and omits the empty page, unlike the installed 1.0.0 CLI. The withdrawal case checks that distinction.

Before and after, a temporary check ran the Rust matcher against each packed product cell, its words (including hyphenated names) and its parenthesized names. All 9,937 checks across 1,063 signals and 126 checks across 36 withdrawals passed. These check FDA wording, not every possible synonym or future spelling.

### Review correction

Restore Kadcyla and Zaltrap and explain rows excluded solely because the query is part of a longer word.
Remove the ado- and ziv- exclusions and pass a shared notice collector through `drug/signals.rs` and `drug/withdrawals.rs`.
Check the three restored searches, both lists’ notices and all 380 names against the pre-ticket CLI.

The first comparison missed the loss of “trastuzumab emtansine” because the product check used the full hyphenated name. After removing the two exclusions, trastuzumab emtansine finds Kadcyla again (1), trastuzumab finds Kadcyla and Herceptin (2) and aflibercept finds the row naming Zaltrap (1). These equal the pre-ticket counts.

### Complete comparison with the pre-ticket CLI

I ran each of the 380 distinct names in `sdlc/records/1409/drug-names.txt` (388 lines including eight headings) through both offline searches before and after. These are counts in the packed data. An offline partial reply with no page and zero retrieved rows counts as zero packed matches only. All 380 withdrawal totals stayed the same (39 hits altogether). The 18 changed signal totals follow. Each omitted row contained the query only in the indicated longer text. For every changed total the notice count matched the difference.

| Search | Before | After | Text in omitted signals |
| --- | ---: | ---: | --- |
| morphine | 3 | 2 | apomorphine |
| omeprazole magnesium | 10 | 6 | esomeprazole magnesium |
| ketamine | 2 | 0 | esketamine |
| prednisolone | 1 | 0 | methylprednisolone |
| prednisolone acetate | 1 | 0 | methylprednisolone acetate |
| progesterone | 2 | 0 | medroxyprogesterone |
| filgrastim | 5 | 0 | pegfilgrastim (4), tbo-filgrastime (1) |
| iron | 6 | 4 | Elmiron, spironolactone |
| sodium | 65 | 63 | disodium |
| fluoride | 2 | 0 | hexafluoride |
| glucose | 11 | 10 | fludeoxyglucose |
| ethanol | 1 | 0 | methanol |
| glycerin | 1 | 0 | nitroglycerin |
| urea | 2 | 0 | hydroxyurea, sulfonylurea |
| vitamin d | 1 | 0 | vitamin deficiency |
| insulin | 20 | 19 | hyperinsulinemia |
| epinephrine | 16 | 9 | norepinephrine |
| atropine | 3 | 2 | homatropine |

Additional signal searches gave these notices in FDA row order, including FDA’s spelling of “fluroquinolone”.

- statin, 24 → 4. `20 more rows have "statin" only inside a longer word: atorvastatin, rosuvastatin, simvastatin and others.`
- quinolone, 6 → 1. `5 more rows have "quinolone" only inside a longer word: fluoroquinolones, fluroquinolone, fluoroquinolone.`
- carnitine, 1 → 0. `1 more row has "carnitine" only inside a longer word: levocarnitine.`

Soma went from 8 to 1 in signals and 1 to 0 in withdrawals for the words listed above. The notice counts every row that passes the source, date and quarter filters and contains the search text only inside a longer word. Limit and offset change the rows displayed. The statin case checks that the second page of one result still reports all 20 excluded rows.
