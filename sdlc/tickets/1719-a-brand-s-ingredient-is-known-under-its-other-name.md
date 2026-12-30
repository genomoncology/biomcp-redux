# 1719 — A brand's ingredient is known under its other name

Status: COMPLETE.
Landed: 59adfe1a209d447fbbc3fcc3407451815ddacf31

Milestone: 1.0.4.
Worth: A, because the reply sets a Major interaction aside that it shows.

## Problem

Found in the last review of 1.0.4, each asked again on December 29, 2026. A brand's ingredients are compared with a source's record by spelling, so the same drug under another name counts as missing.

1. `get drug propranolol interactions --partner Combivent` shows the Major row with Salbutamol and says "No matching ingredient record is shown". Salbutamol is albuterol. The offered call, `--partner "albuterol sulfate"`, finds nothing. DuoNeb the same; Activella and Femhrt with Norethisterone, which is norethindrone. 1.0.3 shows the same rows without the false sentence.
2. `get drug Ecotrin interactions` (Bayer, Alka-Seltzer): `absent`, "Searched for aspirin". DDInter holds aspirin as Acetylsalicylic acid, 654 interactions, and `get drug aspirin interactions` finds it. Fiasp and Novolog the same with insulin aspart.
3. `get drug Prempro interactions` (Duavee) offers `get drug "estrogens, conjugated" interactions`. The name is split at its comma, and the call opens Estradiol. DDInter holds Conjugated estrogens.
4. `search drug Lonsurf --source civic` shows therapy 834, Trifluridine And Tipiracil Hydrochloride, and says that no matching record is shown.
5. `get drug Combipatch interactions` is `complete` with Norethisterone's 303 rows. The product holds estradiol too.

## Outcome

A brand's reply knows its ingredient under every name that BioMCP itself can resolve, and never says that a record is missing which it shows.

## Rules

- An ingredient is covered when the record shown is the one that this source opens for the ingredient's name, however either is spelled, salts included.
- If a record is shown and BioMCP can't tell which ingredient it covers, the reply says exactly that, with the record's name. "No matching ingredient record is shown" stands only where no record is shown.
- An offered call opens the ingredient it names. A name that holds a comma is offered in a form that isn't split.
- `complete` never stands for a brand while an ingredient known to BioMCP wasn't searched.
- What is right today stays: plain names without a partner keep their answers, no row is lost, no further question to FDA for a plain name. A pair becomes partial if a separately filed formulation has a higher level or supplies a missing interaction.

## Proof

- The calls above, both ways round where there is a partner.
- About 140 brands of several ingredients and 93 common names, before and after, side by side: no false sentence, no row lost, no plain name changed; every offered call run, and it opens the ingredient it names or says honestly that the source has none.
- The 60 names compared.

## Where this stands

### Checking the exact pair on both records

A name such as Novolin N can open Insulin human. Its zero rows with lomefloxacin used to hide the Major listing for Insulin human (isophane). The earlier family test checked for a form's name without checking the level of the pair.

The DDInter adapter now compares both complete local row sets before filtering and paging in `ddinter/bundle.rs` and `ddinter/pairs.rs`. It uses the existing BioData interaction claims. For a missing pair or a higher level on another form, `drug/ddinter.rs` marks the reply partial, names each form and level and offers its exact call. Only the selected rows contribute to the result and counts. The same check serves primary and partner names, brands, aliases and plain names. It requires no extra lookup. An explicit bracketed record remains specific to that form.

A partner name can match more than one ID. For Insulin human with Estrone, the original Moderate row is for Estrone sulfate. We keep that row, compare Estrone separately and use its exact ID for the suggested calls. The interactions reader now propagates a malformed internal revision as a cache error. Its allowance for silently omitting the revision was removed.

- The installed data showed 450 family and partner comparisons across 15 families. One pair had differences on both sides, giving 449 distinct unordered pairs. The highest alternative was Major in 176 comparisons across seven families, Moderate in 268 and Minor in six. There were 446 missing rows and four Moderate rows with a Major alternative.
- Route labels add 1,841 comparisons across 54 families, including 50 Major. Those are excluded. The source spelling “topiclal” on Prilocaine remains in the warning set. The shared route check also recognizes “topical ophthalmic”.
- Both directions gave 900 partial replies. All 1,344 suggested calls opened the indicated pair at the stated level. Both directions for Novolin N and Humulin N with lomefloxacin, Exparel and bupivacaine hydrochloride with lidocaine, and Pfizerpen with heparin gave ten partial replies. All 28 additional calls worked.
- Against fcb8d7b2f0, 2,000 other random pairs and 93 plain names had byte-identical command output. This includes the two existing failed lookups for penicillin and alcohol and the absent result for Mucinex in the comparison cache.
- The six positive replay cases failed on fcb8d7b2f0. The explicit Insulin human (isophane) case passed unchanged. The checks include both an empty selection and a retained Moderate row with a Major alternative.

On 882402438b the 18 focused cases passed. The requested case groups passed 1,023 cases with two ignored. All 100 query tests, 21 adapter library tests and eight active structure checks passed, as did Clippy, formatting, generated pages and compatibility.

The comparison commands are in `pair-proof.md`. See `pair-counts.txt`, `pair-level-checks.tsv` and `pair-byte-checks.tsv` for the detailed results.

### Earlier family lookup

The DDInter lookup now compares the words of the full form across the family before removing any salt. The earlier literal search in `drug/aliases/gate/identity.rs:109–120` excluded Insulin human (zinc) because of the parentheses. It then accepted Insulin human, reporting zero for a listed Major pair. The earlier tests checked different drugs but missed different forms of one drug.

`gate/identity.rs` gathers local records, checks the entire name including the words in parentheses, and handles a repeated word in forms such as Insulin aspart (aspart protamine). Shortening can select an unqualified record only when it discards no distinguishing form. A sole route is named. `gate/settlement.rs` tries that family before outside aliases on either side of an interactions question. `gate.rs` names records filed separately. When no single choice is justified it gives a partial answer and offers up to five calls. `aliases/named_get.rs` leaves that explanation in place of a generic miss. This initial change left the native literal search and partner reader unchanged.

### Form checks on December 30

All four new cases failed on the rejected revision and passed on the fix. Lomefloxacin and enoxacin with insulin human zinc now return Major both ways. Heparin with either benzylpenicillin salt returns Minor both ways. Both protamine insulins and liposomal doxorubicin open their own records. Afrin and Rhofade are partial and offer the nasal, ophthalmic and topical oxymetazoline records. All six calls opened the named route.

- For the 190 families, 427 of 461 questions opened the expected record and 34 returned explicit choices. All 54 offered calls opened the indicated record. The inputs include every DDInter name with its parentheses removed and the requested additional salt spellings found in the product file.
- To isolate DDInter, both binaries ran with MyChem and OpenFDA Label disabled on all 6,532 distinct ingredient names in the FDA file. Comma names were passed intact as partners. 1,673 opened records, up from 965 on 1.0.4. The 708 additions had no better word match in the same family. No old ID changed in this comparison. Across both overlapping sets of questions, all 70 suggested calls opened the intended records.
- Of the 708 additions, 93 belonged to families with multiple records. For 13 names, another form had a Major interaction where the selected form had no row. In the earlier comparison, all 143 such pair questions returned zero for the selected record and named the other form separately. Asking by that other ID returned Major for every pair. The list includes 83 pairs for the two iobenguane isotopes. The family comparison includes other levels as well as missing rows.
- With normal source resolution, Folixate now opens Levomefolic acid (calcium) instead of the parent. All 22 partner IDs and levels agree. Salicylic acid now offers its sodium and topical forms instead of choosing Choline salicylate. Salinocaine offers both forms too. Carbachol still misses. DDInter294 is Carbamoylcholine (ophthalmic), which opens under carbamoylcholine. The available records for carbachol and carbamoylcholine have different preferred names and ChEMBL IDs and did not establish an alias. No mapping was added.

The detailed results are in `family-answers.tsv`, `fda-side-by-side.tsv`, `fda-opened.tsv`, `major-family.tsv` and `silent-zero-g2.tsv`. The last file records each pair checked directly. The runs and comparison commands are described in `family-proof.md`.

## What changed

The resolver in `drug/aliases/gate/identity.rs` serves `gate.rs`, `gate/settlement.rs`, `aliases/named_get.rs` and `aliases/search.rs`. It uses the names retained by `drug/alias_lookup.rs` and `drug/name_evidence.rs` and resolves the ingredient against the selected source. DDInter tries the whole name first, then salts, esters, hydrates and solvates supported by the product file and the names stated together on a substance record. It checks the local index and compares IDs. The same choice supplies the ingredient lookup, the suggested call and the fallback for an unanswered interactions question on either side. A route-specific match names the route. An inverted name can use the direct spelling or a record ID. An unresolved comma name is never sent through batch parsing.

Remote sources use the records already read, including each part of a CIViC therapy. A search made under one ingredient still covers only that search. When the ingredient cannot be established, the reply names the record and says so. No new source request is needed for a DDInter identity comparison.

MyChem filed CombiPatch as a synonym on one substance and also returned a product label with the generic description in parentheses. The synonym stopped the product check. Keeping that product evidence in `drug/resolve/named.rs` lets the gate check FDA's listing and retain both ingredients. A different product with a longer brand name does not establish the contents of the shorter name.

## Review calls

| Question | Result |
| --- | --- |
| Propranolol with Combivent or DuoNeb | Major with Salbutamol both ways, partial, only ipratropium offered. The unpaired replies each have 753 interactions. |
| Warfarin with Activella or Femhrt | Norethisterone both ways, partial. The calls offer estradiol and ethinylestradiol respectively. |
| Ecotrin, Bayer, Bayer Low Dose and Alka-Seltzer | Acetylsalicylic acid, 654 interactions. Ecotrin with warfarin is Major both ways. Fiasp and Novolog open Insulin aspart (aspart), 354 interactions each. |
| Prempro and Duavee | Prempro opens Conjugated estrogens, 200 interactions, and offers medroxyprogesterone acetate. Duavee offers Conjugated estrogens. Neither opens estradiol. |
| Lonsurf search at CIViC | Complete with therapy 834 covering both ingredients. |
| CombiPatch | Partial with 303 Norethisterone interactions and an estradiol call. |

## Comparison with 1.0.4

The original nine replays failed before the change. The focused run passed 16 cases, including the negative comparisons for distinct estrogens, proton pump inhibitors, thyroid hormones, insulins and antibody conjugates. The broader run covered drug, MCP, next, section fields, fields, schema and source cases. 1,016 passed and two were ignored. The query library, ratchets, Clippy, formatting, generated reference check and compatibility check passed.

- All 140 review combinations were partial. 25 opened a record for the first time, 56 replies changed including notices and calls, and false missing-record notices beside a record fell from seven to zero. Of 178 suggestions, 157 completed, 20 were absent and petrolatum remained partial. The old run had 48 absent suggestions. All ten suggestions from the twelve paired questions opened the intended record. Midol's Ibuprofen and Prefest's Norgestrel remain visible with uncertain coverage.
- All 93 common names kept status, ID and count. Advil, Sudafed and Excedrin differed in notices or suggestions. No brand lost interactions.
- The prescription file contained 287 ingredient sets under 281 distinct names. 47 changed status, ID or count, including 44 newly opened records. Including changes to notices and suggestions, 88 replies changed. False missing-record notices beside a record fell from four to zero. The seven complete replies were checked individually. Creon and Actonel each point to one DDInter record across the listed forms. The same holds for Md Gastroview, Macrobid and Betaloan Suik. Nicotinamide is DDInter's own substance name. Cipro HC is a different product from Cipro.
- The prescription run followed all 438 calls. 311 completed, 119 were absent across 101 distinct names, 7 failed and 1 was partial. The old run offered 507 calls with 202 absent. None of those absent names matches a main name in the 1,972-record index. The resolver could not verify another name for them. For example, DDInter lists Benzylpenicillin but does not specify the procaine preparation. The seven failed calls had MyChem failures in both builds. The same seven original brand misses and eight brand replies with source failures remain. A missing record establishes nothing about whether a drug interacts.
- With the usual sources available, 178 of the 1,162 other prescription ingredient names opened records, up from 81. Of the rest, 913 were absent, 32 partial and 39 failed. The earlier readings of dibasic sodium phosphate anhydrous as monobasic sodium phosphate and ferric oxyhydroxide as Iron Dextran remain questionable. Neither is a choice between bracketed forms.
- Of 734 questions for 60 names, three answers changed on matched source replies. DDInter now opens Imatinib for imatinib mesylate (672) and Warfarin for warfarin sodium (864). Gardasil 9 lost a suggested call that would have split the vaccine description at its comma. The original comparison also differed on 37 ChEMBL answers when source availability changed. Repeating the old build with the refreshed replies removed those differences. All 734 answers match the preceding build of this ticket.

The comparison files are `brand-pairs.tsv`, `offered-calls.tsv`, `offered-absent.tsv`, `absent-names.tsv` and `ingredient-pairs.tsv`. They include every changed name and remaining miss. The old and new brand summaries are in `judge-old.txt` and `judge-new.txt`.
