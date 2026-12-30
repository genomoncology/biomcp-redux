# 1700 — Two-drug products are found however they are written

Status: COMPLETE.
Landed: 00ce97605433e0bdf2be892fba5bd4470445932c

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

## Where this stands

Read whole FDA names in either word order, recognize forms beginning with a requested name and include kits by generic name.
Remove the suffix dependency from this search and the claim that a combination does not exist. Reserve time for the ordinary search if a count fails.
Check recorded misses, failed and slow counts, independent FDA totals, the prior 60 ordinary searches and 40 seeded names.

In drug/combined.rs and combined/fda.rs use the names supplied by openfda_ingredients.rs, including inverted names, separate ingredients, co-packs, generic kit names and biologic suffixes. Return the shorter helper to private use in aliases/gate.rs and aliases/gate/identity.rs. Align drug/drugsfda/applications.rs and drug/openfda_label/search.rs with the same rules for extra ingredients, including generic names from openfda_label/map.rs. Match whole leading words in the Purple Book adapter stored.rs and read.rs and in drug/purple_book.rs. Keep WHO on its existing identity rule. Recheck the four searches and docs/cautions.md. Add cases and recordings under tests/{cases,replies}/drug, and exercise the two observed count failures in crates/biomcp/tests/runner/drug_name_load/empty.rs using temporary copies of the recorded heart failure search.


The second pass replaces punctuation guesses with source evidence and preserves the original searches on a miss. It supersedes the first report below. FDA totals, paging and the four sources were checked live. The original 1.0.3 comparison includes changes already on main. The latest review below replaces suffix stripping with whole leading words attested by FDA. An ordinary multiword search retains its original notices.

Search for all named ingredients together at Drugs@FDA, openFDA labels, Purple Book and WHO prequalification, keeping whole names first for spaces.
Remove the assumption that an ingredient list is one phrase, and the unrelated free-text label hits it admits.
Check the four searches against recorded replies, fifteen independent FDA counts in multiple spellings and ten unchanged single drugs.

On main the seven application examples still returned zero, the label search returned 989, Purple Book returned zero and the stale WHO copy returned a partial zero. The phrase at drugsfda/search.rs:95 and the corresponding label, Purple Book and WHO name filters never asked for separate ingredients. Existing brand and single-ingredient cases did not require that every ingredient occur together.

The shared search logic belongs beside drug/ingredients.rs, with the source queries in drug/drugsfda/applications.rs, drug/openfda_label/search.rs, drug/purple_book.rs and drug/who.rs and their adapters. Use the existing name splitter and the ingredients stated in each source. Keep the native filters, totals and paging. Cover slash, plus, and, spaces and reversed names in tests/cases/drug and tests/replies/drug. WHO cases reuse a synthetic export because its rows cannot be redistributed.

The live comparison also found product phrase hits for five space-separated pairs, including five amlodipine/valsartan applications against nineteen for both ingredients. A product phrase can name a subset even when no single ingredient has that name. Use the returned ingredients to tell the two situations apart. Keep this choice in drug/widen.rs for subsequent pages. For WHO use the existing identity lookup through a wrapper at the end of drug/aliases/gate.rs. Read the label substance array through openfda_label/{wire,admit,raw,map,dailymed}.rs and export the search functions from the adapter modules. Update docs/cautions.md and sdlc/features.md.

## First report

The four searches now use source ingredients together. WHO candidate retrieval in who_pq/mod.rs keeps the original area and dates. The native totals include records with extra ingredients, identified separately by count and ID on the page. The co-pack cells for NDA212273 and NDA217660 repeat ivacaftor and also list three ingredients in one field. The case distinguishes both from NDA210491. Search continuations keep the choice of ingredient search. The single-drug get path and the identity resolver are unchanged.

On December 30, 2026, independent openFDA queries joined one products.active_ingredients.name clause per ingredient with AND. The CLI matched all fifteen totals with slash, spaces, plus, “and” and reversed slash. Sacubitril/valsartan 18, nirmatrelvir/ritonavir 1, ledipasvir/sofosbuvir 2, elexacaftor/tezacaftor/ivacaftor 2, sulfamethoxazole/trimethoprim 67, lisinopril/hydrochlorothiazide 15, levodopa/carbidopa 51, tezacaftor/ivacaftor 3, sofosbuvir/velpatasvir 3, amlodipine/valsartan 19, emtricitabine/rilpivirine 6, budesonide/formoterol 6, acetaminophen/ibuprofen 13, dolutegravir/lamivudine 21 and ezetimibe/simvastatin 10.

The openfda.substance_name conjunction and label search both returned 45. With spaces, sacubitril valsartan remained partial at both FDA endpoints because name lookup was unfinished. The Purple Book found Opdualag. The stored WHO copy found 15 rows for trimethoprim/sulfamethoxazole and retained its stale warning. All 15 rows read by sulfamethoxazole named trimethoprim. A fresh WHO export was not verified.

Unchanged Drugs@FDA totals were insulin glargine 8, folic acid 57, trastuzumab deruxtecan 1, zinc oxide 1, ascorbic acid 23, sodium chloride 358, valproic acid 67, magnesium sulfate 42 (partial), calcium carbonate 352 and nicotinic acid 36.

## Review and second pass

The first implementation lost five phrase searches because punctuation bypassed the normal name and indication search. The application query also counted ethinyl estradiol for estradiol. A space could miss separate forms or keep unrelated label hits. The extra ingredient count was for one page, Purple Book preferred one order, and WHO missed two comma-separated products.

Use openFDA's count of exact names in records containing all the words to establish whole ingredients, including salt forms and joined co-pack cells. Ask for the native total with those exact names. Fall back to the original search when the source cannot establish a combination or finds no matches. Keep the distinction between a failed read and a zero. Use the existing splitter for WHO, include all Purple Book matches in either order and explain the scope of page counts. Check the lost searches, unchanged rows and totals, independent exact queries in five spellings, paging and request costs.

Use biomcp-adapters/src/openfda_ingredients.rs and its export in lib.rs for the shared count and exact selectors. In drug/combined.rs check slash, plus, “and”, comma and space, including multiword ingredients and reversed order, against the names present together. Remove the special discovery flag in drug/widen.rs. Exercise application and label phrase fallback, exact names, co-packs, page counts, both Purple Book orders and the WHO split. The merged branch returned complete zeros for all five phrases, 174 for estradiol/norethindrone and 0, 2 and 733 for the three spaced examples.

Expose the existing run_of_names helper through drug/resolve.rs from drug/resolve/combination.rs to segment spaces using each source's evidence. Keep the matcher for get unchanged.

The new ingredient count is one unscoped request. Assert it separately from the existing seven label requests in crates/biomcp/tests/runner/drug_name_load/empty.rs. Preserve the original request limits for name expansion, indication and scope. Add the new public count replies to drug/{cber-name-endings,indication,label-discovery,member-values/openfda-label,openfda-label-page,label-display,label-short-codes}.

The combination notice follows the existing label notices, keeping the order that the short-code case checks. Keep the exact selector replies and the fallback replies the green run reads. Discard obsolete name expansions and token-only replies. The active source exports still use the existing fetch feature.


## Second report

One openFDA request counts the exact ingredient names in records containing all the words. The product request joins exact alternatives for each ingredient with AND. The count and result both come from the selected source. Joined cells keep their full spelling, including the vertical bars in some co-packs. In ten cold multiword searches the count request took 320–342 ms. Aspirin made no count request. Fluticasone salmeterol, estradiol/norethindrone and the three ingredients of Trikafta each made two requests in 0.52–0.68 seconds. Ledipasvir sofosbuvir made three label requests including currency in 0.81 seconds. Fallback took 1.11–1.87 seconds for the five phrases. These are individual observations.

All five phrases recovered their 1.0.3 totals from zero. Labels gave 72 for head and neck cancer, 1863 for nausea and vomiting and 47 for norgestimate and ethinyl estradiol. Applications gave 3 for aspirin and extended-release dipyridamole and 2 for polyethylene glycol 3350 and electrolytes. Fluticasone salmeterol went from 0 to 8 applications. Lisinopril hydrochlorothiazide went from 2 to 71 labels and ledipasvir sofosbuvir from 733 to 2. Estradiol/norethindrone went from 4 in 1.0.3 and 174 in the first pass to 15. Thirteen applications have separate exact fields and two more list both in one field. The other 159 contained ethinyl estradiol.

None of the fifteen original application totals changed. The same holds for the 45 sacubitril/valsartan labels, one nivolumab/relatlimab licence and 15 trimethoprim/sulfamethoxazole products. With five spellings the Purple Book returned two licenses for trastuzumab/hyaluronidase, previously one in one order. WHO returned 21 abacavir/lamivudine rows, previously 19. Two use commas. The fresh WHO sync succeeded for the comparison. A later attempt to download the export again timed out.

Independent FDA requests repeated the exact field for each alternative in reverse order. All 36 application combinations and the three label pairs agreed in five spellings including reversed slash. The first acetaminophen/ibuprofen read timed out and all five spellings passed on retry. Paging kept the total and gave different first and second rows for estradiol/norethindrone, fluticasone salmeterol and the ledipasvir sofosbuvir labels.

Additional Drugs@FDA counts were hydrocodone/acetaminophen 150, estradiol/norethindrone 15, amoxicillin/clavulanate 49, fluticasone/salmeterol 8, calcipotriene/betamethasone 10, metformin/sitagliptin 33, amlodipine/valsartan/hydrochlorothiazide 7, oxycodone/acetaminophen 67, ethinyl estradiol/norgestimate 36, bictegravir/emtricitabine/tenofovir alafenamide 3, olmesartan/hydrochlorothiazide 25, carisoprodol/aspirin/codeine 4, timolol/dorzolamide 22, umeclidinium/vilanterol 2, buprenorphine/naloxone 27, lansoprazole/amoxicillin/clarithromycin 4, naproxen/esomeprazole 7, neomycin/polymyxin B/dexamethasone 11, benazepril/amlodipine 15, tramadol/acetaminophen 12 and pioglitazone/metformin 8.

Against 1.0.3 the 30 application and 20 label searches kept all first-page IDs in order and their totals. Applications added 168 identity links already on main. The five WHO searches kept IDs and totals with three differences in the spelling of the applicant. Of ten Purple Book searches, only trastuzumab deruxtecan changed. Main's purple-book-name-endings case requires the additional BLA761139 for this single drug, absent in 1.0.3. No single name was treated as a combination.

The complete Purple Book sweep in crates/biomcp/tests/runner/purple_book.rs originally rejected BLA761170 for trastuzumab and hyaluronidase. FDA's November roster lists that pair in both BLA761106 and BLA761170. Require both in the sweep and check that the second is identified as having an additional ingredient in both orders.

## Final review

Keep the original notices for ordinary multiword names and phrases in drug/combined.rs, drug/purple_book.rs and drug/who.rs. Explain a miss only for a slash or plus, or when the source recognizes all parts separately. Keep the count failure notice. Verify both cases with recorded FDA replies, the Purple Book roster and the WHO example. Check that using the existing shorter helper from drug/aliases/gate/identity.rs through gate.rs removes the extra suffix list without losing any of the 36 application totals. Recheck the 60 single searches.

The all-words count cannot distinguish two known drugs with no common product from two unknown words. In biomcp-adapters/src/openfda_ingredients.rs use the same source's exact name count for either word on such a miss. The two local sources can check their existing rosters in purple_book/read.rs and drug/who.rs. Keep the normal product selectors and result counts. Update only the affected drug cases and captures.

The empty-label-scope request check in crates/biomcp/tests/runner/drug_name_load/empty.rs counts the additional request after an empty ingredient count. Neither count carries the user's indication. The original seven requests and their limits are unchanged.

The short-code case also exposed a second dataset date from the ingredient count. Keep the original Drugs@FDA and label page metadata on fallback in drug/drugsfda/applications.rs and drug/openfda_label/search.rs. Carry forward any stale data or failures from the count.

Register SnapshotSearch.ingredients_known in crates/biomcp/tests/ratchets/content_types/wrappers.txt. This is a local comparison across the roster used only to decide whether to explain a combination miss. It is not a publisher field.


## Final comparison

Rechecked the 60 names and phrases at all four sources against the preceding build. The status, first-page rows and total stayed the same for each. Only warfarin aspirin showed the combination miss because the label source lists both substances separately. Insulin glargine, heart failure and nausea and vomiting now have no combination notice. An empty joint count costs one additional count for separate names unless the text already uses a slash or plus sign. Single words and successful combinations need no additional requests.

The shared helper kept all 36 application counts in slash spelling, with the same returned row and status. An additional live comparison found a difference for estradiol/dienogest. The former six endings missed estradiol valerate. The shared helper returned 3 applications instead of 0, matching an independent exact FDA query for ESTRADIOL VALERATE and DIENOGEST. The recorded case also checks the first application, NDA022252.

The seeded sunscreen names exposed the selector length limit. Count generic names only among labels outside the exact substance query, then ask for the union in one product request. Cover both long lists and the spaced inverted name within Prempro with the same case and adapter files. In the Purple Book use the whole leading words only for combination searches. Keep the existing omitted-product notice for a single name.

## Second review and live comparison

The previous search missed kit labels with no substance array, treated some inverted names as lists and rejected forms outside its suffix list. The new check counts exact ingredient names, keeps whole names in any word order, and accepts a requested name at the beginning of an ingredient on a word boundary. It still excludes ethinyl estradiol for estradiol. A separate notice names the longer forms. A count has three seconds. A single word still starts no count. An ordinary application combination needs two requests. Labels add one count for generic names of products outside the substance matches. The product request joins both sets with OR, so openFDA counts and pages the union.

The two failure cases replay the recorded heart failure label search with a temporary HTTP 500 or a 20-second delay on the joint count. Both originally failed, the latter without rows. Both now give a partial page with one row and a total of 7,624. The notice distinguishes an unread count from a search that could not match the ingredients together.

All 36 application totals in the second report agreed with fresh independent openFDA exact-field queries and one CLI spelling each. None changed. Emtricitabine/tenofovir went from 9 to 52, also 52 with reversed spaces from zero. Bismuth/metronidazole/tetracycline went from zero to 5 and codeine/chlorpheniramine from 1 to 4. Conjugated estrogens returned to 16 from 12, dibasic sodium phosphate to 39 partial from 18. Conjugated estrogens with medroxyprogesterone returned 3 in either order, including the spaced form. Prempro no longer shows an additional ingredient. Estradiol/dienogest gave 3 including estradiol valerate. Trastuzumab/hyaluronidase gave 2 applications. The only deruxtecan record with trastuzumab at each FDA endpoint listed one ingredient. The Purple Book found Rituxan Hycela, BLA761064, for rituximab/hyaluronidase.

With ethinyl estradiol the levonorgestrel labels went from 4 to 64, norethindrone acetate from 16 to 69 and drospirenone from 25 to 31. Norgestimate stayed at 47. Fluticasone/salmeterol returned 8 applications and 33 labels with either the short names or propionate and xinafoate. The previous three label pairs still gave 45, 2 and 71. The 60 ordinary searches all kept their 1.0.3 status. First-page IDs and totals agreed for 59. The remaining Purple Book change is the additional BLA761139 already on main. No ordinary search in that set was treated as a combination.

### Seeded sample

With Python Random(1700), sample 20 terms without replacement from the sorted multiword terms in openFDA's first 1,000 openfda.generic_name.exact counts for labels. Continue with the same generator on products.active_ingredients.name.exact for applications. Search the lowercase text with a one-row page. Two long sunscreen lists first fell back to the typed search. Counting only generic names outside the substance matches kept both selectors within the limit.

| Source | Text | 1.0.3 | Now |
|---|---|---:|---:|
| Labels | methylphenidate hydrochloride | 82 | 82 |
| Labels | calcarea fluorica | 89 | 89 |
| Labels | norethindrone acetate and ethinyl estradiol and ferrous fumarate | 28 | 43 |
| Labels | lidocaine, menthol | 2763 | 210 |
| Labels | brightening skin tint | 37 | 37 |
| Labels | acetaminophen, dextromethorphan hbr, guaifenesin, phenylephrine hcl | 105 | 134 |
| Labels | buprenorphine hydrochloride and naloxone hydrochloride dihydrate | 14 | 41 |
| Labels | loteprednol etabonate | 27 | 27 |
| Labels | polyethylene glycol 3350 | 120 | 120 |
| Labels | lycopodium clavatum spore | 426 | 426 |
| Labels | zinc oxide, titanium dioxide, homosalate, octisalate, octocrylene | 4 | 39 |
| Labels | calcium chloride | 74 | 74 |
| Labels | homosalate, octocrylene, octisalate, avobenzone | 8 | 1627 |
| Labels | milrinone lactate | 19 | 19 |
| Labels | magnesium sulfate heptahydrate | 141 | 141 |
| Labels | strychnos nux-vomica seed | 427 | 427 |
| Labels | ferric oxide red | 15 | 15 |
| Labels | avobenzone, homosalate, octisalate | 1196 | 1912 |
| Labels | cetylpyridinium chloride | 96 | 96 |
| Labels | tribasic calcium phosphate | 42 | 42 |
| Applications | dimethyl fumarate | 25 | 25 |
| Applications | hydroxyzine pamoate | 147 | 147 |
| Applications | oxytetracycline hydrochloride | 14 | 14 |
| Applications | eletriptan hydrobromide | 11 | 11 |
| Applications | diphenhydramine hydrochloride | 109 | 109 |
| Applications | liothyronine sodium | 14 | 14 |
| Applications | chlordiazepoxide hydrochloride | 110 | 110 |
| Applications | vincristine sulfate | 18 | 18 |
| Applications | cyclobenzaprine hydrochloride | 27 | 27 |
| Applications | ampicillin sodium | 101 | 101 |
| Applications | dextromethorphan hydrobromide | 43 | 43 |
| Applications | medroxyprogesterone acetate | 29 | 29 |
| Applications | bupropion hydrochloride | 75 | 75 |
| Applications | oxybutynin chloride | 43 | 43 |
| Applications | cinacalcet hydrochloride | 18 | 18 |
| Applications | bretylium tosylate | 18 | 18 |
| Applications | polyethylene glycol 3350 | 52 | 52 |
| Applications | bupivacaine hydrochloride | 52 | 52 |
| Applications | granisetron hydrochloride | 53 | 53 |
| Applications | hydroxyprogesterone caproate | 8 | 8 |

### Excluded rows and limits

Only lidocaine, menthol decreased in the seeded sample. The old expansion included Icy Hot, Pain Relief and other broad names. I read all 2,763 old labels and compared their IDs with the 210 from an independent FDA request. They share 203. None of the 2,560 excluded labels gives both requested names in its substances or its generic name under the whole-name rule. In 2,468 the product data, generic name, substances and active ingredient text each lack at least one of the two. Another 88 mention both in product data, which includes inactive ingredients. Four explicitly name both in active ingredient text. Two list only lidocaine as a substance, one only menthol and one lists levomenthol with lidocaine hydrochloride.

The old loose-text searches also include other drugs. Of 989 sacubitril/valsartan and 733 ledipasvir/sofosbuvir hits, 945 and 731 respectively were outside the new sets. Each excluded set had one product naming both in product data with neither structured field. Calcium vitamin D returned 9 against 4 in the previous review. Its 9 old loose-text rows were eight risedronate labels mentioning supplements and one calcium and vitamin D product with neither field. The new nine have structured matches. The reply warns about missing labels. A structured search cannot establish every ingredient from loose text or establish that an unlisted combination does not exist.
