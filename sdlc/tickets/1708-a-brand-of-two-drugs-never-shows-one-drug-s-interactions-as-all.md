# 1708 — A brand of two drugs never shows one drug's interactions as all

Status: WITHDRAWN.

Reason: Done: its change landed with 1697 (21436f103e); what was left of it landed with 1719.

Milestone: 1.0.4

## Outcome

Somebody who asks for the interactions of a brand made of two drugs never takes one drug's list for the whole.

## Why

With 1.0.3, asked on December 28, 2026 at DDInter:

| Asked | Answer | What is missing |
| --- | --- | --- |
| Entresto (sacubitril and valsartan) | `complete`, 15 interactions, all of sacubitril | valsartan has 583 |
| Lotrel (amlodipine and benazepril) | `complete`, 426, all of benazepril | amlodipine has 715 |
| Symbicort (budesonide and formoterol) | `complete`, 596, all of budesonide | formoterol has 460 |

A notice names the drug that was asked, but not that the brand holds a second one. 1697 already answers other brands of several drugs, such as Adderall, as `partial`.

## Cause

`with_aliases` in crates/biomcp-query/src/drug/alias_lookup.rs tries each name that a source's record states. For these three a record states one ingredient's name outright and is taken as the drug. The check for several drugs that 1697 added runs only on the way over a salt.

## Change

- The check for several drugs comes first, for every name, at the sources that file by ingredient: DDInter, WHO's two lists, CIViC.
- Such a brand is `partial`. The reply names all its ingredients, says whose interactions it shows, and gives the finished call for each ingredient that it doesn't show.
- No merged list: DDInter's records are about single drugs.

## Not in this ticket

Finding products by their typed ingredients: 1700.

## Proof

- Entresto, Lotrel and Symbicort as cases, red before.
- Twenty brands of two or more drugs and twenty of one, the most prescribed: none of the first is `complete` with one ingredient, all of the second as before.

## Earlier comparison at 74dd81c89d

These results describe the version reviewed on December 28. The second review below changes how BioMCP qualifies a name, including on a native match.

The same branch as 1697 resolves the product once before the selected source tries another name. A combination reply names all ingredients, says which one supplied data, and offers a command for every missing one. If the first ingredient has no record, the reply offers them all. No lists are merged.

The get, search, WHO listing and DDInter partner paths share the status and follow-up logic. A partner call keeps the drug on its original side of the pair. A failed partner lookup can no longer disappear after the interaction status has been set.

### Checks against 1.0.3

Each of these three pairs gave `complete` with zero rows in both directions. The drug omitted in the original direction is in the last column.

| Brand | Partner | Omitted |
| --- | --- | --- |
| Entresto | Potassium chloride | valsartan |
| Lotrel | Enzalutamide | amlodipine |
| Symbicort | Timolol (ophthalmic) | formoterol |

Treximet with Apixaban and NDC, labels and Drugs@FDA disabled gave `absent`. Searching DDInter for Treximet gave `complete` with zero rows. With NDC and Drugs@FDA disabled and a failed label lookup, DDInter108 with partner Treximet gave `partial` without naming the ingredients. The recording substitutes a synthetic DDInter identifier for the same request. The case keeps the failed lookup visible and checks the call for the missing ingredient.

### Results for the three pairs

All six calls are now partial and name both drugs. Entresto shows sacubitril (zero) and offers valsartan. Lotrel shows amlodipine (one major) and offers benazepril. Symbicort shows budesonide (zero) and offers formoterol. Running the six suggested commands returned one major for valsartan, zero for benazepril and one major for formoterol in both directions. With no partner the three displayed totals are 15, 715 and 596 respectively.

Treximet with the three sources disabled shows one naproxen interaction and offers sumatriptan. The replay of the failed label keeps the failure visible and gives the partner call for sumatriptan. The DDInter search shows the naproxen match and offers a search for sumatriptan.

### Thirty brands

The comparison used the same names and expected ingredients as the December 28 survey. Each reply was checked for each ingredient and a command for every missing one.

| Source | 1.0.3 | After |
| --- | --- | --- |
| DDInter | 3 complete on one drug, 27 absent | 30 partial |
| Open Targets | 7 complete on one drug, 23 absent | 30 partial |
| ChEMBL | 3 complete on one drug, 4 partial, 23 absent | 30 partial |
| CIViC | 5 complete on one drug, 2 complete on the product, 2 partial, 21 absent | 29 partial and the source's own Percocet record |

The DDInter replies for Advair Diskus, Breo Ellipta, Trelegy Ellipta, Paxlovid and Phesgo show no ingredient record and offer calls for all ingredients. The other 25 show one ingredient. Phesgo's product rows also name hyaluronidase-zzxf. The replies include it.

The other brands were Percocet, Norco, Adderall, Zestoretic, Hyzaar, Diovan HCT, Exforge, Janumet, Glyxambi, Truvada, Biktarvy, Trikafta, Augmentin, Bactrim, Sinemet, Caduet, Vytorin, Harvoni, Contrave, Lonsurf and Opdualag, plus the four brands in the cases above.

ChEMBL directly matches Lotrel to benazepril and Symbicort to budesonide. These skipped the alias retry in the first comparison. The corrected build retains those records and qualifies them with product evidence. Replaying all 30 recorded ChEMBL lookups verified all ingredient names and calls, including the other two native hits, Trelegy Ellipta and Treximet. CIViC's own therapy 7642 is named Percocet.

The 50-brand comparison, name table and case results are in 1697.

## Earlier comparison at e0e33e728e after the second review

The final check applies to native hits as well as retries. A record with the brand as its own primary name can answer directly, as CIViC does for Percocet. A different record that merely lists the brand as a synonym cannot. Each section and each side of a pair uses the same rule. A call for a missing ingredient starts at offset zero and keeps the other drug and the requested filters.

The current FDA listing distinguishes a single set of ingredients from a product line. The reply for Neosporin names possible ingredients across products without choosing a combination. The vaccine descriptions for Shingrix and Comirnaty stay intact.

### Checks after the second review

At 74dd81c89d, asking for Lotrel targets alone said partial while asking for targets and indications together said complete. Both sections now say partial and each offers its own amlodipine besylate call. Native ChEMBL searches for Lotrel and Symbicort identify benazepril and budesonide as the only drugs shown. CIViC's Atilotrelvir match covers neither Lotrel ingredient, so the reply offers both searches with limit 2. Suboxone with offset 100 and limit 1 now offers naloxone with limit 1 from the start. Following that call returns the first of 85 records.

Replayed DDInter for the same 30 brands. All 30 answers were partial. Every expected ingredient was named and either shown or offered. Advair Diskus, Breo Ellipta, Trelegy Ellipta, Paxlovid and Phesgo had no ingredient record to show and offered all the calls. The other 25 showed one record. For Paxlovid and Trikafta the directory lacks a complete ingredient list. The reply identifies the drugs associated with the product in MyChem and explains the uncertainty.

Replayed the 30 ChEMBL gets too. All 30 said partial, with each ingredient either covered or offered. For the plain MyChem cards, Entresto showed sacubitril, Percocet showed acetaminophen and Symbicort showed budesonide. All three said partial and supplied the other ingredient call.

| Pair, tested both ways | First reply | Ingredient call |
| --- | --- | --- |
| Entresto and Potassium chloride | partial, sacubitril 0 | valsartan 1 major |
| Lotrel and Enzalutamide | partial, amlodipine 1 major | benazepril 0 |
| Symbicort and Timolol (ophthalmic) | partial, budesonide 0 | formoterol 1 major |

All six follow-up calls retained the partner on the right side of the question when the brand came first and on the left when the brand was the partner. The comparison used the recorded source replies and local interaction index. Public cases use synthetic interaction rows.

## Earlier comparison at 34f707ef63

The final check qualifies the original result for single and multiple sections, native and retried searches and either partner position. It changes the status, notice and suggested calls while keeping the original record and count. The first available ingredient and the additional calls stay separate. A follow-up for an unasked ingredient starts on the first page with the original filters and partner.

Ignore directory rows with no ingredients when other rows give a list. Compare salts as the same substance. Ignore the isopropyl alcohol wipe in a kit. Under one brand, different sets of ingredients describe different products. For a product line, name the ingredient shown among up to five choices and give a call for each choice. Count any others. A missing product or an optional directory failure alone leaves a previously complete record intact.

For the common-name panel and request costs see 1697. The public cases use synthetic interactions. The numbers below come from the public-source comparison.

### Comparison on December 29

Ran `combo-new.py` on the 30 brands with cached public replies. DDInter, ChEMBL and Open Targets returned 30 partial answers each. CIViC returned 29 partial answers and one complete answer for its own Percocet record. The script flags that record because it checks ingredient strings. The record names the product itself. Each of the 119 partial answers named every expected ingredient.

The three pairs in `pairs.py` gave these results in both directions. All six suggested calls kept the other side of the pair and found the major interaction.

| Brand and partner | 1.0.3 record retained, now partial | Suggested call |
| --- | --- | --- |
| Entresto and Potassium chloride | sacubitril 0 | valsartan 1 major |
| Lotrel and Enzalutamide | benazepril 0 | amlodipine 1 major |
| Symbicort and Timolol (ophthalmic) | budesonide 0 | formoterol 1 major |

Lotrel again shows the 426 interactions of benazepril on the unfiltered question. The earlier revision chose amlodipine. For product lines the suggested calls start with the ingredient shown, acetaminophen for Tylenol and ibuprofen for Advil and Motrin. Tylenol names five ingredients and counts six more. The focused cases, shared gate tests and structure checks passed as recorded in 1697.

## Where this stands

The third review exposed two mistakes in the order of the checks. A drug name could reach the product directory even after a source identified the substance. A brand could keep a complete result when the directory failed. The final check now uses the evidence from the original lookup, including when the lookup found no rows. A substance keeps that reply unchanged. For a brand, a failed or disabled directory check preserves the records, says that other ingredients may be missing and returns `partial`. A successful directory read with no matching product can keep an existing complete result. A new reading still needs confirmation.

### Coverage after the third review

The gate checks both sides of the pair. With a refused directory read, Yasmin with Dantrolene gives a partial zero for drospirenone in both orders. Following the call for ethinylestradiol gives one major interaction. With the directory disabled, the Symbicort replay uses the approval listing to name budesonide and formoterol, and keeps Timolol (ophthalmic) in the call for formoterol. When the approval is also unavailable, the reply identifies budesonide and warns that other ingredients may be missing.

Combivent Respimat and Airsupra each show 753 interactions under salbutamol, which covers albuterol sulfate. The next call is for ipratropium or budesonide. WHO prequalification lists 24 emtricitabine rows for Truvada, so only tenofovir disoproxil needs a call.

### Lasting checks

The two directory tests cover MyChem, ChEMBL, Open Targets, CIViC, both WHO sources and DDInter. They exercise get, search, multiple sections where supported and each partner position, with both an existing answer and a miss. Refusal, deadline and disablement all require a partial product reply. Substance replies keep the original status, notices and next calls with no directory read. The recorded commands also exercise the name evidence that feeds this decision.

### Final comparison on December 29

The two gate files total 717 lines, down from 733. Against the same stored replies all ten substance questions from the review matched the full 1.0.3 JSON, including next calls, with zero directory requests. After service resumed, Yasmin and Dantrolene still gave partial zeroes in both orders with the ethinylestradiol call. Symbicort with the directory switched off gave the formoterol call with the partner intact.

In `combo-new.py` all 30 brands named all ingredients at DDInter, ChEMBL and Open Targets. All 90 replies were partial. At CIViC 29 were partial and named all ingredients. The remaining reply was CIViC’s own Percocet record. No single-ingredient result was presented as a complete combination.

The six `pairs.py` calls retained the original zeroes with partial status. Running each suggested command found one major interaction, with valsartan, amlodipine or formoterol as listed above. No calls dropped the other side of the pair. The 25 `hard.py` questions and the 123-name comparison in 1697 lost no counts. The two-section Lotrel reply and all three native brand searches were partial.

The comparisons used stored public responses and live reads, with 107 observed openFDA requests including the new recordings. The last 85 extra cross-source combination questions used stored responses only. The full drug run passed 335 of 340 checks initially. All five failures passed in the 39-check rerun, including MCP parity. The three gate tests, eight active ratchets, Clippy, formatting, documentation checks and regenerated reference check passed.
