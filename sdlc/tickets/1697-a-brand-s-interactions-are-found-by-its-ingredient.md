# 1697 — A brand's interactions are found by its ingredient

Status: COMPLETE.
Landed: 8388417a94c81d8b637caca675af020c91e07b13

Milestone: 1.0.4

## Outcome

A brand whose record is a salt is asked by its ingredient too, so `get drug Coumadin interactions` lists what `warfarin` lists.

## Why

Replayed with 1.0.3 on December 28, 2026: `Coumadin`, `warfarin sodium` and `Synthroid` answer `absent`, every source `ok`. DDInter lists 864 interactions for `warfarin` and 664 for `levothyroxine`. An empty answer about interactions is the most dangerous one we can give. WHO's essential list answers 0 for `Coumadin` the same way.

## Cause

`with_aliases` (crates/biomcp-query/src/drug/alias_lookup.rs) tries the names that the found record states. For these brands that is the record of the salt, `warfarin sodium`, and the names of the ingredient itself are not among them. The name lookup of trials and articles already takes the salt off (`salt_base` in name_gather.rs); this older path doesn't.

## Change

- After a record's own names, `with_aliases` tries the ingredient without its salt, found the same way as for trials. If the record names its parent, that name counts too.
- Every source that uses the path gets it at once. List them in this ticket.
- An answer isn't `absent` when the ingredient behind the name couldn't be asked: it is `partial` and says so.
- The reply names the ingredient that it asked for.

## Proof

- The brand names of the 50 most prescribed drugs in the USA, each at DDInter: the same total as their ingredient, before and after. Any that still differ are explained.
- `Coumadin`, `Synthroid`, `warfarin sodium` as cases, red before.
- `Glucophage` and `Plavix`, which work today, answer as before.

## Earlier comparison at 74dd81c89d

These results describe the version reviewed on December 28. The second review below changes how BioMCP qualifies a name, including on a native match.

DDInter, WHO eEML, WHO prequalification, CIViC, Open Targets, ChEMBL and MyChem keep the selected source's own match first. On a miss the drug card's product lookup runs before any ingredient or synonym can supply the answer. Product records such as labels and approvals still follow their own names. No change to trials, articles or adverse event reports.

The salt-only combination check is gone. MyChem product rows or Drugs@FDA can settle the ingredients without opening a card for the first one. A label can supply its generic name. The ChEMBL copy keeps explicit “component of” names before filtering exact synonyms. A name lookup that cannot check the product now says so. A zero from an unchecked alias search is partial and omits the total. See 1708 for combination and partner results.

### Checks against 1.0.3

- Coumadin, warfarin sodium and Synthroid gave `absent`. Glucophage and Plavix gave 642 and 614. With MyChem off, Synthroid and Ritalin gave `absent`.
- Searching DDInter for ketamine hydrochloride with a limit of one gave zero on both pages. The recorded case expects a total of two on each page and checks Ketamine then Esketamine when the original name is repeated.
- The WHO prequalification search for Coumadin gave zero without naming warfarin. The recorded case checks the ingredient on the miss. The separate WHO eEML case checks the four listings for warfarin.
- The DDInter and WHO prequalification files in the case are synthetic. The label outage uses the existing synthetic 503 response. The product names and calls come from the reported replies.

### Prescription comparison

For the 50 brands on the 2024 ClinCalc list used in the original comparison, DDInter gave 36 complete matches to the ingredient total on 1.0.3 and 46 after this change. All 36 retained their totals. Glucophage still gives 642 and Plavix 614. The ten additional matches are below.

| Brand | Ingredient at DDInter | Total |
| --- | --- | ---: |
| Synthroid | levothyroxine | 664 |
| Ventolin HFA | salbutamol (albuterol) | 753 |
| Desyrel | trazodone | 694 |
| Flomax | tamsulosin | 517 |
| Ritalin | methylphenidate | 358 |
| Cymbalta | duloxetine | 752 |
| Ultram | tramadol | 745 |
| Vistaril | hydroxyzine | 727 |
| Zofran | ondansetron | 645 |
| Flexeril | cyclobenzaprine | 624 |

Adderall and Norco are partial. Adderall shows 220 for amphetamine and offers dextroamphetamine. Norco shows 625 for acetaminophen and offers hydrocodone. Mounjaro and tirzepatide are both absent from the stored DDInter files. Flonase remains absent while fluticasone gives 473. The reply says the name sources could not check whether Flonase contains several drugs. The shared salt list does not strip propionate. It was left unchanged to preserve label and trial matching.

Coumadin and warfarin sodium each give 864. With MyChem off the label supplies the generic name for both Synthroid (664) and Ritalin (358). The Levolet reply explicitly says it used levothyroxine, and the Flomax reply names tamsulosin. Those are readings of the source records, without any country inference.

### Cost of a miss

The selected source tries the typed name first. After name resolution a remote miss costs one more name request at most, including for a combination. A hit can still require fetching the actual record. There is no remote loop through spellings.

- For Phesgo the request log shows one MyChem product lookup. CIViC made a typed search and one ingredient search. ChEMBL made its two native typed searches and one preferred-name search for the ingredient. Open Targets made two searches and reused its cached data version. DDInter made no network request for the interactions.
- The Coumadin miss in WHO prequalification used four MyChem reads, one Drugs@FDA read and one label read to settle the name, then a local lookup. The reply names warfarin. DDInter can use one more MyChem read for an official spelling after an ingredient miss, then tries one alternate official name locally. Ventolin HFA reaches salbutamol this way.

### Name table

The name table run `1697` asked 734 questions about 60 names with the same inputs and stored replies as `1.0.3-baseline`. The comparison found 653 unchanged answers, 61 changed answers and 20 classified as unanswered. Eight of the 20 were unfinished WHO eEML lookups. The other 12 had a new source rejection but still gave partial answers. Both commands exited 2. The comparison used the one executable fetched for the live questions. Findings from that run and subsequent corrections are distinguished below.

#### One ingredient

| Name | DDInter interactions | CIViC search results | Why |
| --- | --- | --- | --- |
| Coumadin | absent → 864 | 2 → 5 | warfarin |
| Flomax | absent → 517 | 1 → 2 | tamsulosin |
| Synthroid | absent → 664 | 2 → 3 | levothyroxine |
| warfarin sodium | absent → 864 | unchanged | warfarin |
| imatinib mesylate | absent → 672 | unchanged | imatinib |
| STI571 | 672 as before | 0 → 16 | ChEMBL gives imatinib. The DDInter record now explains the name it used. |

#### Combinations

Each changed lookup below formerly returned zero or absent. The new result is partial. A number counts only the named ingredient. “No hit” means the reply offers calls for every ingredient. A dash means the comparison found no change.

| Name | Ingredient tried | DDInter | ChEMBL | CIViC | Open Targets | WHO prequalification |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Truvada | emtricitabine | 32 | 1 | 10 | — | 24 |
| elexacaftor/tezacaftor/ivacaftor | elexacaftor | 22 | 1 | 1 | 1 | No hit |
| nivolumab/relatlimab | nivolumab | 13 | 1 | — | 3 | No hit |
| sacubitril/valsartan | sacubitril | 15 | 1 | 7 | — | No hit |
| trimethoprim/sulfamethoxazole | sulfamethoxazole | 295 | 1 | 3 | — | 15 |

For all twelve changed cells in the last three rows, MyChem rejected the joined input. The card checked the separate names. The rejection stays visible, which is why the comparison sets those answers aside.

#### Misses and notices

- WHO prequalification still found zero for Coumadin, Flomax, MK-3475, Plavix, STI571 and Synthroid. The new notices report warfarin, tamsulosin, pembrolizumab, clopidogrel, imatinib and levothyroxine respectively. Imatinib mesylate and warfarin sodium also stayed at zero. Recognizing their bases avoids a label read.
- DDInter and WHO prequalification both added a notice on misses for adagrasib, amivantamab, daraxonrasib, datopotamab deruxtecan, divarasib, glecirasib, olomorasib, sotorasib, tarlatamab, teclistamab and vusolimogene oderparepvec.
- WHO prequalification also added a notice on misses for emapalumab, filgrastim, ketamine, sacituzumab govitecan, tisagenlecleucel, trastuzumab deruxtecan and warfarin. WHO eEML changed the notices for datopotamab deruxtecan and sotorasib, both still zero.
- Some of these notices incorrectly described a secondary synonym as the ingredient, such as Choice for warfarin. The correction limits that wording to a preferred drug name or its ingredient. It excludes a label’s preferred brand. Replaying datopotamab deruxtecan and sotorasib confirmed that their misses no longer call Datroway and Lumakras ingredients.
- Gardasil 9 changed from zero or absent to partial in CIViC, DDInter and WHO prequalification. The product row says “Vaccine, Recombinant”. The correction keeps that description with the vaccine and checks the single product against the matching rows.
- WHO eEML did not finish the additional searches for Coumadin, Flomax, Gardasil 9, STI571, Synthroid, Truvada, nivolumab/relatlimab and sacubitril/valsartan. An unfinished search now omits the claim that the ingredient had no match. Replaying available replies found one listing each for Coumadin and warfarin sodium, preserved Synthroid's one listing using the label's full generic name, and restored Gardasil 9 to zero.

### Verification

The full drug case run passed 471 of 475. Three drug card cases and the resolution table exposed extra reads on product lines, label fallback and failed MyChem resolution. After the fixes all 55 drug name cases passed, including those four. The 30 native source cases, five DDInter cases, eight WHO eEML cases and eight enabled ratchet checks passed. The four focused ingredient cases, including the added native ChEMBL case, passed again on the final code. Clippy passed for the three changed crates with warnings denied.

The comparison directory holds the original replies. The later checks used recorded replies, including all 30 ChEMBL lookups and the WHO searches above. Missing HTTP replies in a separate offline cache check were excluded from the counts.

## Earlier comparison at e0e33e728e after the second review

The one check now runs on the original question after native retrieval and any retry. It checks both names of an interaction pair, every requested section and nonempty searches. A source's own main name settles the question without another network request. A synonym on a different record does not. Otherwise BioMCP checks the FDA National Drug Code directory for exactly the typed brand. Every product must supply the same active ingredient list. A missing list, inconsistent sets, longer names or an unfinished read cannot establish that.

Older approvals and synonyms can still help find a record. The answer remains partial and names the interpretation, explains the uncertainty and offers a call by ingredient. A name no source recognizes keeps the previous status with a warning that the answer says nothing about that drug. The full ingredient comes first. DDInter only gets the shortened spelling when the full one failed to match and the shorter one is a drug there.

### Checks and costs after the second review

The 19 reported commands were run first at 74dd81c89d. Levolet with Crizotinib returned a complete zero both ways, Flomax returned 517 as complete, and the disabled checks for Kaletra on the left and Breztri returned absent. Septrin carried no warning. The two-section Lotrel get and all three native searches were complete. Tecfidera matched two drugs. The vaccine replies split descriptions into drugs and the naloxone follow-up retained offset 100.

With the new check, Levolet and Flomax are partial and offer levothyroxine and tamsulosin, respectively. Septrin keeps absent on get and a complete zero on search. Both explicitly say no source knows this name as a drug and ask for ingredients. Kaletra in either position and Breztri are partial when the name sources cannot check them. Tecfidera and Vumerity each return only the full fumarate name. One Tecfidera listing lacks an ingredient list, so that result is partial. Vumerity is complete. See 1708 for the combinations and the remaining review commands.

The first review's cases still check Treximet with disabled and failed sources, Synthroid and Ritalin with MyChem off, both pages of ketamine hydrochloride, the Coumadin WHO prequalification miss, and all three pairs in both directions. Coumadin, Vistaril and Glucophage keep the ingredient results but now say partial because the current directory has no exact product. Warfarin sodium, Synthroid, Ventolin HFA and Plavix can answer completely.

For an uncached lookup, a native primary name adds zero requests. A current brand takes one NDC page, capped at 200 rows. An incomplete page cannot establish agreement. Coumadin, Flomax, Levolet and Lotrel take that page and one Drugs@FDA page. The Septrin miss needs five name requests in total, one each to the directory, approvals and labels, and two to MyChem including its ChEMBL copy. DDInter checks its own index locally. A remote source can get one ingredient lookup after settlement, with record reads on a hit. WHO eEML checks the full salt before trying the shorter name on a miss. Ventolin HFA also uses one MyChem spelling lookup for salbutamol. There is no request for each remaining ingredient until the caller follows a suggestion.

The name table and prescription totals above belong to the earlier comparison. No new name table was run for this revision.

### Verification of the new rule

The gate test starts with both complete and absent replies. For each drug or ingredient source (DDInter, WHO eEML, WHO prequalification, MyChem, ChEMBL, Open Targets and CIViC) it applies the four recorded situations to search, get, two sections where supported and both DDInter partner positions. It checks one name resolution across sections, the status, the explanation and the ingredient calls. Product and document lookups such as approvals and labels retain their existing behavior.

The gate test, all seven focused case files and `make docs-check` passed. Formatting and Clippy with warnings denied passed for the changed crates, including the test targets. The recorded DDInter and ChEMBL comparisons and six pair follow-ups are detailed in 1708. This revision did not repeat the full drug suite.

### What is left

Repeating a ChEMBL name search for Vistaril with limit 1 and offset 1 can still give zero. The generated continuation carries the synonym selector and reaches hydroxyzine hydrochloride, the second of two results. This is separate from the DDInter paging fix.

## Earlier comparison at 34f707ef63

The established record takes priority. The ordinary source and synonym lookup still chooses the records, including the partner, before any new ingredient lookup. A substance's own or official name keeps that answer. A brand missing from the current directory alone gives no reason to downgrade an existing answer. If a supplementary check fails, its notice stays with the record. A failed read needed to find the record still counts as a failure.

For a new match, the current FDA directory has to confirm one ingredient for a complete answer. An older approval can suggest an ingredient. It cannot confirm a current product. The full spelling is tried first and the answer and follow-up use the spelling that matched. A combination or a brand with different formulations qualifies all relevant replies as described in 1708.

### Regression checks

Reproduced the losses on e0e33e728e against 1.0.3. The affected DDInter totals were aspirin 654, insulin 297, vitamin C 25, Tylenol 625, Advil and Motrin 681 each, and Humira 353. Paracetamol kept its 625 records but gained an unwarranted warning. The search for Tecfidera returned one row with an unwarranted partial status. Aspirin with Coumadin had no result, while 1.0.3 returned a partial zero. The cases use synthetic interactions and public name records.

The panel in `common.py` contains 93 distinct names. The extra 30 were atorvastatin, amlodipine, gabapentin, losartan, hydrochlorothiazide, furosemide, rosuvastatin, pantoprazole, sertraline, tramadol, montelukast, ondansetron, simvastatin, bupropion, clopidogrel, duloxetine, apixaban, amiodarone, carvedilol, allopurinol, Lipitor, Synthroid, Coumadin, Flomax, Ventolin HFA, Naprosyn, Ativan, Keppra, Toprol XL, Protonix.

### Request costs

A primary name such as warfarin adds no remote read. The aspirin and paracetamol replays each use the same two MyChem reads as before. After the original lookup a brand check can read one directory page of up to 200 products. An unlisted brand can also need one Drugs@FDA page. A co-pack without ingredients can need the associated MyChem product rows. The Septrin miss made six requests with an empty cache, two MyChem reads including its ChEMBL copy, one label read, one NDC read and two Drugs@FDA reads. The initial name lookup and the later ingredient check both asked for the missing approval. DDInter checks spellings locally. Ventolin HFA and Bayer Aspirin also need a substance spelling from MyChem. WHO eEML can try the shorter name after the full salt misses. Other ingredients cost nothing until the caller asks for them.

### Structure and scope

The NDC adapter uses the shared openFDA page decoder and the directory publisher's terms. Missing lists are optional on the wire. The type inventory identifies the directory result as name resolution. The gate tests now live with the drug resolution tests, and failed product reads retain their error classification. No dependency or ratchet exception was added. The separate ChEMBL Vistaril paging issue above remains open. The earlier prescription and name tables were not rerun for this correction.

### Comparison on December 29

Against the same cached public sources, the 123 questions in `common.py` had no lost or reduced count and no change of identity for any record that 1.0.3 showed. For 106 the status and count matched. Eight gained records. The nine changes of status alone were all product lines.

| Reason | Names and interaction counts |
| --- | --- |
| One ingredient confirmed in the directory, now complete | Ambien 736, Synthroid 664, Ventolin HFA 753, Toprol XL 774 |
| A new reading without confirmation, now partial | Bayer Aspirin 654, Cymbalta 752, Coumadin 864, Flomax 517 |
| Several products, same records, now partial | Tylenol 625, Advil 681, Motrin 681 |
| Several products, no record selected, now partial | penicillin, alcohol, Sudafed, Robitussin, Excedrin, NyQuil |

Aspirin, vitamin C, insulin, Humira and paracetamol retained the counts above. Aspirin with Coumadin returned one interaction and identified warfarin. The 25 questions in `hard.py` included a complete one-row Tecfidera search, the two vaccines, native searches, two sections, the disabled Kaletra check and the Suboxone offset. The two gate tests include the observed rate limit on the optional directory check for Glucophage, which keeps 642 interactions. All eight focused case files, all eight enabled ratchets, formatting, Clippy with warnings denied for all targets in the three affected crates, and `make docs-check` passed.

## Where this stands

The Lotrel replay exposed a sweep error at `/result/parts/1/reply/next/1/args`. The indications page must retain `--fields=attribution`. The sweep now checks that flag separately and requires both sections to keep their warnings, statuses and ingredient calls.

The selected MyChem card identifies noradrenaline, imatinib mesylate, warfarin sodium and thyroxine even when other records also match. The count alone no longer sends a substance to the product directory. The four cards matched 1.0.3 with the directory off. A refused MyChem row or empty exact ChEMBL search also keeps the source's reply.

ChEMBL's two-section replay resolves a preferred name, then loads details with a different heading for the same ID. `name_pages/native.rs` now keeps that first match. The Open Targets test proxy lacked a route for the directory request made after a word match. The resolution table changes one exit for Excedrin PM. The sources identify three ingredients, so the answer offers all three calls and returns partial instead of absent.

For a search by brand, the rows determine coverage. Truvada's results, notices and next calls at MyChem and Open Targets match 1.0.3. When BioMCP searches by ingredient, the query on the returned page determines coverage. Searching for emtricitabine can find a combination row while missing records for tenofovir alone. The Truvada searches at WHO prequalification, WHO eEML and CIViC and the Symbicort search at WHO eEML now return partial and offer the other ingredient first. For an empty search the original candidate notice and call take precedence. Otherwise the message describes only the sources asked.

All four ingredient searches failed before the correction and passed afterwards. The two brand searches passed both times. The STI571 replay with the recorded directory response matched the original ChEMBL candidate notice and call.

The earlier filtered run passed 1,078 cases, including the two failures from the interrupted run. The help examples passed separately in the documentation checks. The live MCP case stayed disabled. All 860 tests across the four libraries, eight active ratchets, Clippy, formatting and the generated reference check passed.

The third review exposed two mistakes in the order of the checks. A drug name could reach the product directory even after a source identified the substance. A brand could keep a complete result when the directory failed. The final check now uses the evidence from the original lookup, including when the lookup found no rows. A substance keeps that reply unchanged. For a brand, a failed or disabled directory check preserves the records, says that other ingredients may be missing and returns `partial`. A successful directory read with no matching product can keep an existing complete result. A new reading still needs confirmation.

### Review commands

The 23 reported commands were compared with 34f707ef63 and 1.0.3 using the same stored public replies. The replay case uses synthetic DDInter and WHO rows. The counts here are from the public replies.

- With the directory refusing requests, Yasmin still shows 259 interactions for drospirenone. The search and both orders of the Dantrolene pair are partial. Both zeroes have a call for ethinylestradiol, which gives one major interaction.
- Ziac, Ultracet, Symbyax and Anoro Ellipta keep 689, 745, 798 and 101 interactions. Their notices cover hydrochlorothiazide, tramadol, fluoxetine and umeclidinium respectively. Their missing ingredients are bisoprolol, acetaminophen, olanzapine and vilanterol.
- WHO prequalification returns seven rows for insulin. With labels disabled it returns zero for aspirin and offers the original MyChem call. Metformin, warfarin and ibuprofen keep their original replies during label failure. So do sotorasib, tirzepatide, lecanemab and albuterol sulfate at DDInter. With labels off sotorasib stays absent and retains its ChEMBL call.
- Combivent Respimat and Airsupra each keep all 753 salbutamol interactions. The next ingredient is ipratropium or budesonide, respectively. WHO prequalification shows 24 emtricitabine rows for Truvada and offers tenofovir disoproxil. Missing ingredients come before record links so the five-choice limit does not hide the call.

### Request costs now

A substance needs no directory request. A brand can add one directory page. The original approval result is reused even on a miss. The Septrin replay now takes five name requests with a cold cache, two MyChem requests including the ChEMBL copy and one each for the label, directory and approvals. DDInter reads its stored files for spelling checks. No other ingredient is fetched on behalf of the caller.

### Lasting checks

The two directory tests cover MyChem, ChEMBL, Open Targets, CIViC, both WHO sources and DDInter. They exercise get, search, multiple sections where supported and each partner position, with both an existing answer and a miss. Refusal, deadline and disablement all require a partial product reply. Substance replies keep the original status, notices and next calls with no directory read. The recorded commands also exercise the name evidence that feeds this decision.

### Final comparison on December 29

At the time of this comparison the two gate files totaled 717 lines. Against the same stored replies all ten substance questions from the review matched the full 1.0.3 JSON, including next calls, with zero directory requests. After service resumed, Yasmin and Dantrolene still gave partial zeroes in both orders with the ethinylestradiol call. Symbicort with the directory switched off gave the formoterol call with the partner intact.

Of the 123 questions in `common.py`, 107 had the same status and total. No count decreased and no existing record changed identity. Both versions failed to give an answer for alcohol. The comparison cannot establish an interaction count for that name.

| Change | Names and totals |
| --- | --- |
| Gained a confirmed ingredient | Ambien 736, Synthroid 664, Ventolin HFA 753, Toprol XL 774 |
| Gained a reading without current confirmation | Bayer Aspirin 654, Cymbalta 752, Coumadin 864, Flomax 517 |
| Kept the records and qualified a product line | Tylenol 625, Advil 681, Motrin 681 |
| Named a product line without selecting one record | penicillin, Sudafed, Robitussin, Excedrin, NyQuil |

The 25 questions in `hard.py` preserved every earlier count. Septrin stayed absent on get and complete with zero rows on search, with the unknown-name notice. Aspirin with Coumadin found the warfarin interaction. The 1.0.3 zero for each of the three brand pairs stayed visible as partial in each order. All six follow-up commands found one major interaction. See 1708 for the 30 brands.

The comparisons used stored public responses and live reads, with 107 observed openFDA requests including the new recordings. The last 85 extra cross-source combination questions used stored responses only. The full drug run passed 335 of 340 checks initially. All five failures passed in the 39-check rerun, including MCP parity. The three gate tests, eight active ratchets, Clippy, formatting, documentation checks and regenerated reference check passed.
