# One answer to which drug a typed name means

Status: stopped for good by Ian on January 2, 2027. BioMCP builds no table of its own that merges sources; names come from the original sources when a question is asked. The table was built, never used by a command, and three readers found wrong drugs in it, see [What three readers taught](#what-three-readers-taught). The names in `drug-names-test.tsv` stay as test cases.

**What:** BioMCP carries one table of drug names, built by a script from public files and joined by the publishers' own numbers. Every command that takes a drug name asks it. Today about 9,900 lines in 99 files work that out anew for each source, with word lists that nobody keeps current.

## Sources

| File | What it states | License |
|---|---|---|
| FDA substances (openFDA) | names with their kind, the salt's parent, the active part, WHO's numbers (INN, ATC) and the numbers of NCI, RxNorm and ChEMBL | CC0 |
| FDA products now sold (NDC) and approved (Drugs@FDA) | the ingredients of a brand | CC0 |
| EMA's list of medicines | the ingredients of European brands | free to reproduce, also commercially, if every copy names EMA ([legal notice](https://www.ema.europa.eu/en/about-us/about-website/legal-notice)) |
| RxNorm, the part free to use | which substances are ingredients of their own, which are forms, and the ingredients of 4,160 brands, vaccines and mixes included; it carries FDA's number | no license needed |
| NCI Thesaurus | more names and codes, with FDA's number, and groups such as insulin or ACE inhibitor | CC BY 4.0, named |

Names that FDA's file has only from a licensed book (WHO's drug dictionary, the Merck Index, Martindale) stay out: 8,697. ChEMBL is asked live, because its license (CC BY-SA) would bind the whole table.

The table and the notices shipped with the program carry the credit: "Source: European Medicines Agency, list of medicines, [date]", and NCI's beside it.

## Which substances are the same drug

A substance RxNorm lists as an ingredient is a drug of its own. Any other form joins its drug when one of these says so, asked in this order: FDA's link from salt to parent, RxNorm's link from form to ingredient, FDA's link from hydrate to dry substance, FDA's active part. **A join is refused when another source speaks against it:**

- FDA names another active part for the form than for the drug (isosorbide mononitrate isn't isosorbide), or RxNorm names another parent.
- The two hold different isotopes. Radioactive iodide isn't iodide.
- WHO numbers them apart and RxNorm doesn't join them. Heroin isn't morphine, tegafur isn't fluorouracil.
- The parent is a single element, or a part without a number of its own at WHO, USAN or RxNorm.

Refused means that the form stands as a drug under its own name. A wrong join does more harm than a missing one, so where the sources don't settle it there are two drugs and both are shown. None of these rules reads a word of the name.

**The form stays visible.** The table says which drug a name means and which form was asked for. `get drug` opens the record of that form where the source has one, as today, so testosterone cypionate and hydrocortisone acetate keep their cards and IDs. Searches use the drug, and the reply names the form: penicillin G benzathine, Doxil and Dysport must never read as if they were interchangeable with their relatives.

## What a name means

- FDA's official name comes first. Otherwise every source is heard, and where they disagree the reply shows all: MMF is monomethyl fumarate and mycophenolate mofetil, CM-101 is nebokitug and ZD0101.
- A brand means the set of its ingredients as a product list states them; FDA's brand entry on a single substance doesn't count. Two products of one name with different ingredients give both. Homeopathic mixes don't count as a brand's contents. When a source gives the contents only in part, as EMA does for HyQvia, the reply says so; the brand doesn't pass for a single drug.
- A longer brand (Cabenuva Kit) answers for the shorter name only when RxNorm or NCI knows the short one.
- A name counts as a drug when it has a product, an INN, a USAN or a RxNorm number, or when NCI files it under pharmacologic substances. A target such as KRAS isn't one: the reply says that it is a protein and offers `--target`. A group such as insulin is called a group, with its members.
- Capitals, hyphens and spaces don't count. No other letter is dropped and no spelling is corrected; a plus sign is kept.

## When a name isn't there

One function asks the table, then ChEMBL (through MyChem), then NCI, **for every command alike**: `get drug`, `--drug-stages`, `--drugs`, `--target`, interactions, labels. A name found in the table costs no request; one that isn't costs at most the two that `get drug` makes today. If nobody has it, the reply says that no drug list knows it, with the table's day, and the source is searched for the words as typed.

## Targets

FDA's substance file names a target for 7,481 drugs. It stands beside NCI's and is shown as "listed in FDA's substance file" with the kind of action, never as FDA's finding. The build checks each UniProt number against UniProt's name and leaves out one that doesn't fit: the file gives glucagon's number for the GLP-1 receptor.

## Size and refresh

24,579 drugs with 172,000 names, 8,000 NCI entries without an FDA number and 42,800 products: 1.9 MB compressed, inside the program. A script builds the table before each release, writes each file's date into it and prints what changed; a release stops when a file is older than two months.

## Measured on December 31, 2026

| Names | Table |
|---|---|
| The reader's wrong answers, 24 names asked again | none leads to a wrong drug now |
| 2,245 brands on EMA's list, 1,540 human brands on Health Canada's that the table knows | 92% and 92% agree by program; the rest, read one by one for EMA, are other wordings, not other drugs. Health Canada's list isn't a source, so it is the fair test. A few brands hold something else there than in the US: Unisom is doxylamine here, diphenhydramine there |
| 435 of our recorded names | 410 right, 4 missing, 17 the same drug under another record. Four differ: insulin becomes a group, divalproex a drug apart from valproic acid (RxNorm), glucose apart from dextrose, epoetin alfa falls under FDA's broader epoetin. Since the card keeps its record, no ID may change |
| 200 at random from ChEMBL | 162 right, 35 missing (ChEMBL is asked live then), 3 where FDA is more precise |
| 120 as sponsors write them in ClinicalTrials.gov | finds 10 that today's program doesn't, misses 2 that it finds |
| 1,132 gene names | 31 also name a drug, such as EPO and DDC; KRAS, MET and RET don't |

**Known gaps:** an ingredient that nobody numbers, as in many vaccines, is shown in the list's own words; 5,066 of Health Canada's brands are missing, mostly a maker's name before the substance ("Auro-pravastatin"); HyQvia lacks its hyaluronidase, because EMA lists only the immunoglobulin; RxNorm says "radium" for Xofigo, so both show.

## What goes

Everything in the four slices of the [earlier design](../designs/1608-drug-names.md), and since then `purple_book/stored.rs`, `ctgov/stages/names.rs` but for the registry's free text, the 72 and the 22 salt words, the 107 words of `ingredients.rs`, `abbreviations.rs` as far as FDA or NCI list the short name, and `common_words.rs`.

What stays: choosing the record of a source, the limits on requests, and the reading of the registry's free text such as "drug A 10 mg tablet", which now asks the table for each part.

## Order of building

Done when every recorded name keeps its answer and ID or gets a better one that is listed, the old paths are gone, and the lines of code are counted before and after.

1. The table, its script, its check, and one function: name in; drugs, form and reasons out. The names in the table above become its test. No command changes.
2. `--drug-stages`, `--drugs`, `--target`: new in 1.1, nobody depends on them.
3. `get drug` and `search drug`.
4. Interactions, labels, approvals, companion tests, WHO.
5. Safety reports, articles, trials, gene-drug pairs.

**Between steps 1 and 2** a second fresh reader, who hasn't seen these tests, checks the built table with names of their own: WHO's drug classes one by one, salts, esters, isotopes, isomers, combinations, European and US brands, and names that aren't drugs.

**The bar for each command:** on both readers' cases and the recorded names, no wrong drug where today's program is right. One such case, and the command stays on its old path until the rule is mended, never by a word or an exception for one drug.

Each step deletes what it replaces in the same landing, keeps commands and fields, and keeps the recorded names green.

## What three readers taught

The table was built three times (branch of ticket 1739), and each time a reader who hadn't seen the tests broke it. The last build checked all 9,745 joins against FDA's structures and refused 598. Still, 13 names lead to another drug where the program without the table is right, and 24 that it opens stand apart from their drug. They are in [drug-names-test.tsv](drug-names-test.tsv), which any later table must pass.

- **The publishers' own links join what a pharmacist keeps apart.** RxNorm lists sodium citrate dihydrate as a form of citric acid, and FDA's links agree. A check of one against the other can't refuse that join. What is kept apart needs a source that says so, such as RxNorm listing both as ingredients.
- **A structure shows that a part is inside, not that it is the drug.** Acebrophylline holds ambroxol and a theophylline acid.
- **No structure is published for RNA drugs, peptides and polymers,** so a rule that asks for one splits them from their salts (Spinraza, Giapreza, Veltassa).
- **Counting right names doesn't find the wrong joins.** 915 of 984 names were right. The wrong ones turned up when the reader read the joins themselves.
- **Products of several drugs:** for 73 of 97 combinations the program without the table names every ingredient already. Of the other 24 the table knows about 13.
