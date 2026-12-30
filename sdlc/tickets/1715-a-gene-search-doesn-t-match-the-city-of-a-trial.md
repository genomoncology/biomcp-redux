# 1715 — A gene search doesn't match the city of a trial

Status: COMPLETE.
Landed: b51a0398c36cc00a61ebfcc62213995281c40611

## Problem

`search trial --gene KRAS --phase 3` gives `complete` and a total of 1,023. Among the first ten are a bone graft, a heart failure trial and an RSV antibody.

Cause, measured on December 29, 2026: BioMCP sends `query.term=KRAS`, which searches ClinicalTrials.gov's BasicSearch area. That area includes `LocationCity`, and the registry takes KRAS for the city of Graz: `AREA[LocationCity]KRAS` finds 939 phase 3 trials, the same 939 as with `AREA[LocationCity]"Graz"` added. Without city and facility 84 are left. EXPANSION[None] doesn't help (1,018), nor does COVERAGE[FullMatch] (951).

Phase 3, all / by city / by facility / by neither: KRAS 1,023 / 939 / 0 / 84; PAH 2,412 / 254 / 10 / 2,148; ACE 288 / 1 / 48 / 239; MET 2,652 / 0 / 51 / 2,601; EGFR, BRCA1, NRAS, TP53, CFTR, LDLR, APOE: none by place.

The reply warns trial by trial that KRAS isn't mentioned, but not beside the total.

## Wanted

- A gene, variant or other term that isn't a place never matches by city, facility, country, state or investigator. Trials that match both by place and by text stay. This holds for `--gene`, `--variant`, `--query` and every other route that sends general text, and for counts.
- Somebody who searches a place has the options for places; a `--query` that finds nothing without places but something with them says so and offers the call.
- The number of trials whose returned record doesn't name the gene stands once, beside the total, not only row by row.
- PAH and MET stay wide because other words match. Look at what matches there and say it, or narrow it if there is a clean way.

## Proof

- KRAS phase 3: about 84, and none of the first 60 is there only because of a place.
- The 16 genes above before and after, with every trial that disappears explained by a place.
- `--drugs` (1687) unchanged.

Milestone: 1.1, before the KRAS video.

## Where this stands

- **Changes:** a gene no longer matches a trial by a site's facility, city, state, country or postcode alone. This holds for `--gene` and for the gene in `--variant "KRAS G12C"`.
- **Goes:** no trial whose record names the gene outside its places.
- **Stays:** `--query`, positional text and `--keyword` go out exactly as in 1.0.3. The PM decided this after the review of the first form, which held every word of a general text and was reverted: it needed a parser and a length budget, and "melanoma Boston" fell from 521 trials to 5.

### The form of the query

`query.term` stays as it was. The gene goes out once more, in `filter.advanced`, beside the other filters:

`AREA[BasicSearch](KRAS) AND (NOT AREA[LocationSearch](KRAS) OR AREA[ConditionSearch](KRAS) OR AREA[InterventionSearch](KRAS) OR ...)`

- As a filter of its own, nothing in the text beside it can change what it binds to. The first form lost that: `--gene KRAS --keyword 'lung NOT breast' --keyword 'heart NOT cancer' --phase 3 --exact-term` rose from 274 to 5,393. It now gives 37, and 0 with `--id NCT05919823`.
- The gene of a variant has only the part in brackets, since a variant is also searched in the criteria, which the general search leaves out.
- The text areas are those of the registry's general search, then criteria (`EligibilitySearch`), publications (`ReferenceCitation`, `SeeAlsoLinkLabel`) and posted results (`BaselineMeasureTitle`, `BaselineClassTitle`, `OutcomeClassTitle`; `OutcomeSearch` has the titles and descriptions of posted outcomes). The list is in `ctgov/filters.rs`.
- `NOT (place AND NOT text)` looks the same and isn't: the registry miscounts it.

### Measured on December 30, 2026, one request at a time

| Gene | Phase 3 before | after | All phases before | after |
|---|---|---|---|---|
| KRAS | 1,023 | 95 | 3,326 | 1,064 |
| PAH | 2,412 | 2,161 | 11,304 | 10,810 |
| ACE | 288 | 240 | 2,364 | 2,247 |
| MET | 2,652 | 2,610 | 27,878 | 27,822 |
| RET | 39 | 35 | 428 | 423 |
| KIT | 250 | 249 | 6,610 | 6,603 |

- **No trial that names its gene is lost.** For these six genes the whole record of every trial that disappears, over all phases, was read: 2,941 trials, none names the gene outside its places. Without the publication and result fields there were three, all for KRAS: NCT00700102 (a cited publication), NCT01918761 and NCT01478594 (a posted baseline measure). For 21 more genes up to 300 lost trials each were read, about 3,400: none.
- Other genes that read as places: GAN 4,360 / 290, MPL 5,780 / 282, AR 9,419 / 2,198, WAS 158,274 / 154,048. Without a change: EGFR, BRCA1, NRAS, TP53, CFTR, LDLR, APOE, BRAF, ALK in phase 3; PTEN, ERBB2, NTRK1, ROS1, IDH1, FLT3, JAK2, PCSK9, TTR and VHL over all phases.
- KRAS is 95, not 84: eleven trials name KRAS in their record and also have a site in Graz.
- The rows left keep the order they had, for every gene request in the test cases and the whole KRAS list.
- Time of one registry request, twelve genes in turn, twice: median 0.18 and 0.19 seconds before, 0.19 and 0.20 after. No request is added.

### Decided here

- **When the text is one gene-shaped word.** A sentence for every word in capitals would come for 34 of 35 ordinary texts with an abbreviation (HIV, NSCLC, COPD, USA, UCLA, MRI). What the returned rows say doesn't tell them apart either: 7 of the first 10 rows don't write KRAS, and 7 don't write NSCLC. So the sentence and the offered `--gene` search come only when the whole text is that one word: 10 of the 35 (among them HIV, UCLA, ALS), and always for KRAS alone, but not for "KRAS melanoma".
- **Page calls from an earlier version go on with their own list.** Pages of the new form carry a mark in their token; a token without it is asked in the old form to its end. The page calls 1.0.0 gave for KRAS returned all 1,023 rows, each reply complete. A saved search keeps its words. `saved changed` lists what it lost, but compares only the totals above 500 trials.
- **People stay.** In phase 3 only one ACE and three KIT trials match by a person or an affiliation alone, and a person's name is a fair general search.
- **MET and PAH stay wide, and the reply says why.** 1,982 of PAH's 2,161 match only because the registry files a drug of the trial under the class "Polycyclic Aromatic Hydrocarbons"; MET also finds "met" and "meet". Turning off the registry's other words (`EXPANSION[Term]`) isn't clean: EGFR would lose 169 of 1,122 trials, LDLR 105 of 115. Leaving drug classes out would change totals for another reason than places.
- `--drugs` with `--gene` counts the same trials as the list. Without a gene its request is as before.

### After the second review

- **Text with OR beside a variant or gene.** The parts of `query.term` were joined with AND, which binds tighter than OR. In phase 3, 'heart OR lung' beside `--variant "KRAS G12C"` matched 6,559 trials in 1.0.3; the right number is 25, or 0 with `--id NCT05919823`, a schizophrenia trial. A text, or a variant, now gets brackets when an OR, AND or NOT stands outside its own quotes and brackets and more is joined to it. The registry reads only capitals as operators. A text alone, without an operator or in the person's own brackets goes out as in 1.0.3. So does one with an open quote or bracket, which the registry refuses then as now. With `--keyword`, every part had brackets already. Page calls from an earlier version keep the old text.
- **The number of rows that don't write the gene** now also reads the official title, the acronym and the reason a trial stopped, which every reply holds. NCT02322736 writes "KRAS/NRAS-wt" only in its official title.
- **Left:** `--variant "KRAS exon 2"` still matches NCT07623200, whose only link to KRAS is a site in Graz. BioMCP's reader of variants knows a gene only before a protein change, such as G12C; its exon forms ("exon 19 deletion") take none. That would need a new parser. `--gene KRAS --variant "exon 2"` holds the gene.
- **Left:** the gene FAS loses NCT01541215, whose posted results write FAS for "full analysis set". That isn't the gene.
