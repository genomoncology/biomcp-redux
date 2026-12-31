# One answer to which drug a typed name means

Status: approved for 1.1 by Ian on December 31, 2026: "This release." The design is being checked; no code yet.

**What:** BioMCP carries one table of drug names, built by a script from public files and joined by the publishers' own numbers. Every command that takes a drug name asks it. Today about 9,900 lines in 99 files work that out anew for each source, with word lists that nobody keeps current.

## Sources

| File | What it states | License |
|---|---|---|
| FDA substances (openFDA, UNII) | every name with its kind (official, common, code, brand), a substance's active part, and the numbers other publishers give it (NCI, RxNorm, ChEMBL) | CC0 |
| FDA products now sold (NDC) and approved products (Drugs@FDA) | which active ingredients a brand holds, also for brands no longer sold | CC0 |
| RxNorm, the part free to use | which substances are ingredients of their own and which are only forms of one | no license needed |
| NCI Thesaurus | more names and codes, with FDA's number on the entry | CC BY 4.0, named |

ChEMBL is asked live, as today, when the table lacks a name. Its license (CC BY-SA) would bind the whole table, so none of it goes in. MeSH and full RxNorm stay out.

FDA's substance file also names the target of 7,481 drugs, most with the target's UniProt number, which leads to the gene. It has what the NCI Thesaurus lacks outside cancer: 21 drugs at PCSK9, afimkibart and duvakitug at TL1A, suzetrigine at NaV1.8, erenumab at the CGRP receptor. `search drug --target` and the drugs of a target's trials get their targets from both.

## Which substances are the same drug

The first rule that applies decides. None reads a word of the name.

1. RxNorm lists the substance as an ingredient: it is a drug of its own. Potassium citrate, tenofovir alafenamide.
2. FDA says that the substance is its own active part: it is a drug of its own, with or without water. Enfortumab vedotin, fluticasone furoate.
3. RxNorm lists it as a form of an ingredient: it is that ingredient. Enalapril maleate, clobetasol propionate.
4. FDA names one active part that isn't a bare ion: it is that part. Haloperidol decanoate.
5. Otherwise it stands alone.

A reply names the form that was asked for beside the drug.

## What a name means

- FDA's official name comes first, then a product sold under exactly that name, then other names and codes, then products whose brand begins with it.
- A brand means the set of its ingredients. A brand of several products with different ingredients (Robitussin) means several, and the reply lists them.
- A biosimilar's brand means its substance (Mvasi: bevacizumab); the reply names the brand's own product.
- A code or name that two drugs share means both. CM-101 is nebokitug at FDA and ZD0101 at NCI. The reply shows both and offers the call for each. Nothing is guessed.
- A drug name counts the same without regard to capitals, hyphens and spaces. No letters are dropped and no spelling is corrected.

## When a name isn't there

ChEMBL is asked live, through MyChem as today, then NCI, because new codes come in every week and ChEMBL knows more brands from outside the US. If neither has the name, the reply says that no drug list knows it, with the table's day, and the source is searched for the words as typed. A code that no public list ties to its drug stays unknown: TQC2731 for bosakitug, AK102 for ebronucimab.

## Size and refresh

27,425 drugs with 235,000 names, 46,000 products and 16,700 NCI entries that have no FDA number. That is 2.5 MB compressed and 11 MB as plain text, so it ships inside the program. Nothing has to be downloaded first, and a lookup makes no request.

A script builds the table from the four files and writes their dates into it. It runs before each release, prints what changed, and a release stops when a file is older than two months. Replies that lean on the table give its day.

## Measured on December 31, 2026

A trial of the table, against today's program:

| Names | Table | Today |
|---|---|---|
| 435 of our recorded names with a known answer | 407 right, 3 missing. The other 25 lead to another record of the same drug, except fluoride and Prestalia | the answers were recorded from it |
| 200 drawn at random from ChEMBL: every class of medicine, and 60 drugs in development | 173 right, 24 missing, 3 where FDA is more precise, such as KO-947 = edaxeterkib | 194 right, 3 not found, 3 differ. It reads ChEMBL itself, so this draw favors it |
| 120 as sponsors write them in ClinicalTrials.gov, 24 fields of medicine | finds 8 that today's program doesn't, such as BHV-7000 = opakalim | finds 2 that the table doesn't |

In the last group both agree on 48 and never name different drugs. Neither knows the other 61: free text such as "Metformin Pill", or codes that no list has.

So the table doesn't make `get drug` better at single names, which it does well today. It gives every other command the same answer, joins salts and codes by number, names both drugs of a shared code, and takes the place of the lists.

## What goes

Everything in the four slices of the [earlier design](../designs/1608-drug-names.md), and since then `purple_book/stored.rs`, `ctgov/stages/names.rs` but for the registry's free text, the 72 and the 22 salt words, the 107 words of `ingredients.rs`, `abbreviations.rs` as far as FDA or NCI list the short name, and `common_words.rs`.

What stays: choosing the record of a source (the reference label before a repackager's), the limits on requests, and the reading of the registry's free text such as "drug A 10 mg tablet", which now asks the table for each part.

## Order of building

Done when every recorded name gives its answer or a better one that is listed, the old paths are gone, no lookup makes more requests than before, and the lines of code are counted before and after.

1. The table, its script, its check, and one function: name in, drugs and reasons out. No command changes.
2. `--drug-stages`, `--drugs`, `--target`: new in 1.1, nobody depends on them.
3. `get drug` and `search drug`.
4. Interactions, labels, approvals, companion tests, WHO.
5. Safety reports, articles, trials, gene-drug pairs.

Each step deletes what it replaces in the same landing, keeps commands and fields, and keeps the recorded names green. A reply that changes is listed with the old and the new answer.
