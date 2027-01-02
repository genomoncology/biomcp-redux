# Changelog

## 1.1.0

This release finds the drugs against a target and says how far each one is in trials. Several searches count differently than in 1.0.4, because they matched records they shouldn't have or missed some. It removes no command, option or JSON field. The last part lists what to check in a program that reads the replies.

### From a target to its drugs

- **List the drugs against a gene, protein or mutation.** `search drug --target KRAS` lists the 92 drugs that the NCI Thesaurus ties to KRAS, each with its other names and a link to its record. `target` is what NCI says the drug acts on. `class` alone means that NCI only files the drug in a class such as KRAS G12C Inhibitor. A gene's other names work too: TROP2 and TACSTD2 give the same 25 drugs. If NCI ties no drug to the target, the reply says so and offers the search in trials.
- **Find a new drug by its code name.** `search drug RMC-9805 --source ncit` finds zoldonrasib, its other names and its target, KRAS G12D. `ncit` is a new source, the NCI Thesaurus. It needs no key.
- **List the drugs in the trials of a target.** `search trial --intervention KRAS --drugs` reads all matched trials on ClinicalTrials.gov and lists each drug name once, with its number of trials and a link to one of them. BioMCP doesn't decide which of them act on the target. A trial can test a drug without naming its target, so each page says that such drugs can be missing and offers `search drug --target KRAS`.
- **See how far up to 20 drugs are in trials.** `search trial --drug-stages sotorasib adagrasib divarasib` gives, for each drug, the highest phase of a trial that tests it, that trial with its status and sponsor, and how many of its trials are open. BioMCP adds the names NCI has for a drug. Add another name with a bar, as in `'sotorasib|AMG 510'`. Two companies can give two drugs the same code. A trial that gives only the code counts when one of its sponsors also has a trial that names the drug. `trials_only_by_code` counts the others, and `named_only_by` says when nothing but a code names the trials. An experimental arm may give the drug alone while another gives it in combination. BioMCP counts the trial as testing the drug if every arm giving it is experimental. The trial also counts if every combination arm is experimental and at least one arm goes without the drug. Otherwise the trial stays unsettled. A tie with the highest tested phase appears in `unsettled_same_phase`. Each row counts the trials it set aside: `trials_as_background`, `trials_as_comparator` and `trials_unsettled`.
- **These three lists come in pages.** A page holds at most 18,000 characters, because some apps cut longer replies, and says first which part of the list it holds. `--limit 20` gives at most 20 drugs a page, and `--next-page` takes the value that the reply gives for the next one.
- **A gene's trials lead to its drugs.** A trial can name only a drug and not the gene. `search trial --gene KRAS` now offers the list of drugs against KRAS, and that list offers the call for their stages in trials.

### Trials

- **A gene search no longer matches the city of a site.** ClinicalTrials.gov reads KRAS as the city of Graz, so `search trial --gene KRAS --phase 3` counted 1,023 trials, 928 of them only for a site there. It now counts 95. Hospitals, states, countries and postcodes no longer count either. The same holds beside a variant: `--gene KRAS --variant "exon 2"` finds 48 trials, where 1.0.4 found 51. A trial that names the gene anywhere else in its record stays, also in a publication or a posted result. The reply says how many of the trials it shows don't write the gene. Trial text and `--keyword` search as before; when the whole text is one word such as KRAS, the reply offers the search with `--gene`.
- **Trial text with OR no longer gets past a variant.** `search trial 'heart OR lung' --variant 'KRAS G12C' --phase 3 --exact-term` found 6,559 trials, because the registry read the variant as part of the second half. It now finds 25. A text with OR, AND or NOT stands in brackets of its own beside a gene or variant.
- **A reply that leaves out some of the trials or drugs you asked for says so first.** When `get trial` with many IDs didn't fit into one reply, it was `complete` and named the rest further down. It is now `partial`, its first notice says "13 of 20 trials are in this reply; 7 are left", and it offers the call for the rest. The same holds for `get drug` with several drugs.
- **Trials read together keep more of each card.** `get trial NCT05313009 NCT03600883 arms` now shows for each trial its link, why it was stopped, whether it has results, its study type and purpose, and its first three conditions and interventions. `omitted` names what is left out.

### Drugs

- **Count and list the new drugs of a year as FDA does.** `search drug --source drugsfda --approved-from 2026 --approved-to 2026 --novel-drugs` keeps new drugs and new biologics together and leaves out biosimilars: 62 applications on December 31, 2026. Without the option, the reply counts them as one group too. In 1.0.4 it counted 49 new drugs and hid the other 13 among the biologics. The numbers count applications; FDA counts a drug once even if it has two. For years before 2004, Drugs@FDA lacks some approvals, and the reply says so.
- **A product of two or more drugs is found however you write it.** `search drug sacubitril/valsartan --source drugsfda` found nothing and now finds 18 applications, also with "and", a plus sign or a space, and in the other order. The same works for labels, the Purple Book and WHO's prequalified medicines. The label search finds 45 labels. It found 990, with other drugs such as captopril among the first ten. The total can include products with a further ingredient.
- **A numbered part of a label is found.** `get drug Jemperli label --source openfda-label --label-section clinical_studies:14.2` said that the label has no part 14.2, though it does. The reply now gives its text. If BioMCP can't tell where a part begins or ends, the reply is `partial` and offers the whole section. If the number isn't there, it lists the ones that are.
- **FDA's reason for an approval is read from more letters.** `get drug Jemperli approvals` now quotes why FDA approved the change in four of its supplements; 1.0.4 read one. When a letter is a scan that BioMCP can't read, the reply now says so.
- **Another substance's interactions no longer pass for the asked one's.** `get drug "salicylic acid" interactions` gave the 218 interactions of choline salicylate as `complete`, and ferric oxyhydroxide those of iron dextran. The reply is now `partial` and offers the other record as a call of its own. Another salt is still shown, with a notice: for lithium citrate you see lithium carbonate. `calcium` or `zinc` alone lists the salts that DDInter holds. It gave the first one.
- **A CAR-T or a vaccine has a label history.** `get drug Yescarta label-history` found nothing, because Drugs@FDA leaves out the products of FDA's biologics center. The reply now lists the 21 label versions on DailyMed, and `--find` searches their text. If DailyMed has several labels under a name, such as Fluzone, the reply offers each one.
- **A safety signal search no longer returns another drug whose name contains yours.** `search drug ketamine --source fda-safety-signals` showed two reports about esketamine. It now finds none and says that two rows have the name only inside a longer word. The same holds for `--source fda-withdrawn-approvals`.
- **A companion test is found by the drug's licence number.** FDA's list spells some drugs wrongly but prints the licence number beside each biologic. BioMCP joins that number to the Purple Book and names the licence in the reply. `search diagnostic --source fda-cdx --name "trastuzumab emtansine"` found nothing and now finds the four rows for Kadcyla. With the Purple Book switched off or unreadable, a search by name is `partial`.
- **A companion test is found under the marker's other names.** `search diagnostic --source fda-cdx --biomarker CD274` found nothing, because FDA prints PD-L1. `HER-2`, `MSI High` and `Claudin 18.2` found nothing either. BioMCP now asks HGNC and the NCI Thesaurus whether the typed name and FDA's are one gene or one concept, includes those rows and names the spellings it searched. CD274 finds the 15 tests for PD-L1, and HER2 also finds the tests that FDA prints only as ERBB2. The three spellings that 1.0.4 knew by heart (MSI-H, BRCA, CLDN18.2) now come from the NCI Thesaurus. A name that neither source gives to one marker, such as `BRCA1/2`, finds only its own wording. If that finds no test, the reply is `partial` and lists the markers FDA prints.
- **A brand that FDA's Purple Book prints beside others is found.** `search drug RhoGAM --source purple-book` answered 0, because FDA prints "Micrhogam, Rhogam" for that licence. 96 brands found nothing, among them Fluzone, NovoSeven and Gamunex-C. `get drug FluMist approvals` now also says that Drugs@FDA leaves such products out. `get drug Fluzone label` said there is no label; it now offers the six on DailyMed. If DailyMed has labels under the licence but none titled with the brand, the reply offers them by title and opens none.
- **A newly licensed vaccine, cell, gene or blood product is recognized.** After `sync purple-book --file` with a newer list, a product licensed since then also gets the note that Drugs@FDA leaves it out, with its licence.

### Articles and genes given by number

- **An empty PubMed search offers Europe PMC.** PubMed finds nothing for `search article '"HRS-7058"'`. The reply now offers the same search at Europe PMC, which also reads the full text of open articles and finds two.
- **A gene given by its number is searched by its symbol.** KRAS is also `HGNC:6407` and `3845`. Europe PMC, LitSense and Semantic Scholar searched for such a number as a word. `search cell-line --gene 3845` found nothing. It now finds the same 5,688 cell lines as `--gene KRAS`, and the reply names the symbol. If the number can't be looked up, that source isn't searched and the reply says so.
- **A gene opens only by a name that a source lists.** 1.0.4 dropped a leading "c" or a hyphen from a name it didn't know. `get gene COS` opened MID1, `CT-BP` opened TBP, and cTNT, cardiac troponin T, offered TNNT1. Now BioMCP compares the name with HGNC's own, hyphens and spaces aside, and then asks the NCI Thesaurus. cMYC still opens MYC and cMET opens MET. HGNC's approved names count too: insulin opens INS, and `get gene "androgen receptor"` opens AR. When only NCI gives the name to a gene, the reply offers that gene and is `partial`: TNNT2 for cTNT, EGFR for HER-1. COS and CT-BP are not found. MST-1 names both MST1 and STK4, so the reply offers both. Article and trial searches follow the same rule: `search article --gene cMYC` found no gene and now searches MYC.
- **A hyphen in a gene's name no longer hides the gene you mean.** HGNC lists TSC-1 as another name of CCL26, COX-2 of PTGER2 and PARP-1 of TIPARP. So `get variant "TSC-1 R692*" clinvar` was `absent`, and trials for COX-2 and PARP-1 counted none. Where HGNC has the same letters for another gene, BioMCP now also asks UniProt and the NCI Thesaurus which gene they give exactly this spelling. COX-2 opens PTGS2 and PARP-1 opens PARP1. The reply names the other gene and offers the call for it. When the letters are another gene's symbol and the sources disagree, as for TTF-1, don't know the spelling, as for HK-1, or can't be read, the reply is `partial` and offers every candidate. When the letters are only another gene's alias, HGNC's gene stays unless both sources name the other one. With a variant, the gene whose records state the variant is the answer: TSC1 for `TSC-1 R692*`, and ABCC1 for `MRP-1 G671V`. In a trial search, `--gene BRAF --variant B-RAF-V600E` finds what `"BRAF V600E"` finds.
- **The next page after `--exclude-retracted` works.** The call that 1.0.4 offered was refused.
- A PubMed search with a bracketed tracer name such as `[18F]FDG` that finds nothing now says so. It used to fail.

### Hosted servers

- **A withheld abstract comes with its reason.** When the license doesn't let a hosted server show an abstract, the reply was `complete` with a mark. It is now `partial`, says why and, if the paper names a registered trial, offers that trial's results. The link to the paper stays.
- **A cBioPortal study nobody has read is left out of restricted use.** cBioPortal can add a study that commercial use may not see. In restricted mode, a study is now left out until its terms have been read. The reply says so and links to the study. On December 31, 2026 all 556 studies had been read. Other uses are unchanged.

### What to check in a program

- **Status.** `get trial` and `get drug` with several IDs are `partial` while some IDs are left for the next call. `get drug NAME interactions` is `partial` when DDInter has only another substance or another salt. Withheld abstracts on hosted servers and unclear label parts are `partial` too. All of these were `complete`. The exit code stays 0.
- **Batches of trials.** Because each card says more, one reply can hold fewer trials: 13 of 20 in our example, where 1.0.4 gave 16. Follow `next` until it offers no further page of IDs.
- **Gene names.** A name that opened a gene only without its leading "c" is now not found. A name that HGNC and UniProt don't list takes one more request, to the NCI Thesaurus, and the reply is `partial` when NCI can't be read or only offers a gene. `--disable-sources ncit` switches it off, and such a name is then `partial` too.
- **Companion tests by marker.** `search diagnostic --source fda-cdx --biomarker` takes up to three more requests, to HGNC and the NCI Thesaurus. A gene's name can find more tests than in 1.0.4. The reply offers another spelling as a next call only when it did not search it, because the NCI Thesaurus gives that spelling to something else too. A search that finds no test is `partial`, where it was `complete`, unless HGNC or the NCI Thesaurus says which marker the name is. Any search is `partial` when one of the two can't be read.
- **Totals.** Saved numbers for trial searches with `--gene` or `--variant`, for safety signals and for products of several drugs can change, for the reasons above. A page call for a gene search that 1.0.4 gave goes on with its old list to the end.
- **Drug lists.** With `--drugs` and `--drug-stages`, the reply has `drugs` or `drug_stages` where a trial search has `items`. A list of drugs from the NCI Thesaurus has a schema of its own, `biomcp.drug-ncit-page/1`. These lists refuse `--offset`.
- **`search drug --target`.** 1.0.4 refused it with exit code 2 and pointed to `get protein KRAS chembl`. It now answers, and still offers that call for the drugs ChEMBL lists.

## 1.0.4 (2026-12-30)

This release is about answers that said less than the source holds, or "none" where there was something. It removes no command, option or JSON field.

### Drugs

- **A brand with several ingredients no longer passes one of them off as the whole.** In 1.0.3, `get drug Entresto interactions --partner "Potassium chloride"` said there was no interaction. It had looked at sacubitril alone; valsartan, the other ingredient, has a major one. The reply now says which ingredient it covers, names the others, is `partial` while one is missing, and offers the calls for them. For a brand name sold as several products, such as Tylenol, it lists up to five ingredients and counts any others. The same holds when the brand is the partner, and for searches: `search drug Truvada --source who-pq` found nothing, and now shows 24 records for emtricitabine and offers tenofovir disoproxil fumarate.
- **More brands lead to their drug.** `get drug Coumadin interactions` and `get drug Synthroid interactions` found nothing. They now answer for warfarin and levothyroxine, and the reply says how the name was read.
- **A drug is found under its other name, and its other forms are named.** `get drug Ecotrin interactions` and `get drug "olmesartan medoxomil" interactions` found nothing, because DDInter lists acetylsalicylic acid and olmesartan. Both now answer, and the reply says how the name was read. When another form of a drug has a stronger interaction, the reply says so: `get drug lidocaine interactions --partner Exparel` said there was none. It is now `partial` and names liposomal bupivacaine, which DDInter lists as Major.
- **A brand says when BioMCP couldn't check its ingredients.** If FDA's product list can't be read, an answer for a brand is `partial` and says so. A plain substance name, such as `imatinib mesylate`, isn't affected.
- **A biologic is found without FDA's four-letter ending.** `search drug teclistamab --source purple-book` answered 0, because FDA lists it as teclistamab-cqyv. 169 such names found nothing. Products that combine the drug with another, such as Keytruda Qlex, are named in a notice.
- **Companion tests are found by the names people use.** At `--source fda-cdx`, `--name "trastuzumab deruxtecan"` and `--biomarker` with `MSI-H`, `BRCA` or `CLDN18.2` found no test. When a marker is searched in FDA's spelling, the reply says so.
- **Every row of a Drugs@FDA search links to FDA's page for that application.**

### Variants

- **An insertion or deletion asked by its rs number gets its ClinVar record.** `get variant rs113993960 clinvar` (CFTR F508del) and `rs80357906` (BRCA1) came back without one.
- **A ClinVar record belongs to the change you asked about.** For rs334, rs429358 and other rs numbers, 1.0.3 showed a record of another change, or of several changes together. BioMCP now compares the change itself with ClinVar's description. If ClinVar can't be reached, the reply says that it could not check.

### Trials, articles and safety reports

- **Naming the gene twice no longer hides trials.** `search trial --gene BRAF --variant "BRAF V600E"` finds 511 trials, the same as with `V600E`. It found 317.
- **A safety search says how far FDA's data reach.** A period after the newest report was answered with 0 and `complete`. The reply is now `partial`, gives the date of the newest report, and leaves out months that aren't there yet. If none of the months are, `received_counts` is left out.
- When a drug's names match more articles than BioMCP read, the reply says so. A source you switched off is no longer said to have been searched. A DailyMed version in a label's history links to that version. When PubTator reports that it couldn't retrieve a paper, the reply says that the annotations couldn't be read and offers to ask again. It used to say that PubTator's index lacks the paper.
- A trial search written in the registry's own syntax, such as `AREA[InterventionSearch](KRAS OR BRAF) AND AREA[Phase]PHASE3`, no longer claims that a drug name was looked up.

### Proteins

- **Protein domains answer when InterPro is slow or busy.** BioMCP asks once more if InterPro wants a short wait. Otherwise it answers within seconds with its saved copy and that copy's date, or says that InterPro refused the request or couldn't be reached.

### Agents that connect over MCP

- **A call that can mean only one thing is answered.** `{"search":{"condition":"melanoma"}}` was refused because `action` was missing. A trial search also takes `drug`, several statuses, and a `city` or US `state`. The reply says in `read_as` how the call was read. A call that could mean two things is still refused, with both calls ready to send.

## 1.0.3 (2026-12-26)

This release fixes gene names that opened another gene, searches that listed or counted the wrong records, and drug searches that ran out of time. It answers both faults in issue 299. It removes no command, option or JSON field.

### Genes

- **A gene's other name opens that gene.** In 1.0.2, `get gene CISK` dropped the C and opened KCNE1. CISK is another name for SGK3, and that gene now opens. For a name that HGNC does not list, BioMCP checks UniProt's reviewed human records before it tries another spelling. When UniProt gives the name to several genes, as with CAPC, the reply lists them and chooses none.
- **A name in a UniProt record that holds several genes opens the gene that carries it.** `get gene H2ABBD` opened H2AB2 and now opens H2AB3. H4FO (H4C15) and SCYA4L2 (CCL4L2) had the same fault.
- **Trial and article searches know these names too.** `search trial --gene HER1` and `search article --gene HER1` now search for EGFR. In 1.0.2 they found nothing.
- `search protein --gene TTF1` said its answer was for TTF1, although the first protein belongs to NKX2-1. The reply now names both genes and says that UniProt also matches other names.
- When UniProt can't be read in full, or gives a name to a gene that HGNC does not list, the reply is `partial`, says what is missing and chooses no gene. It offers the genes it could match and keep.

### Drugs and drug-gene pairs

- **A drug search that finds nothing no longer looks up every name twice.** In 1.0.2, that kept `search drug "valproic acid" --source ema` busy until its 20-second limit. It now answers in about 5 seconds, and a repeat takes less than one. EMA names that differ only by a space or a hyphen are still found.
- **A drug search that says it is unfinished no longer gives 0 as its total.** When it has found nothing, it leaves out `page`, `result.total` and the source's `count`. Sources that always give a total leave out `result`. A finished search still says 0.
- **Every page of a CPIC search by brand name holds the drug's pairs.** `search pgx --source cpic --drug Coumadin --limit 1` finds warfarin's 7 drug-gene pairs, but the next page it offered said there were none. Plavix had the same fault.
- **A gene that CPIC lists under an older symbol opens.** CPIC still lists GBA1 as GBA. `get pgx --gene GBA --source cpic` said that CPIC has no record of the gene. It now opens under either name.
- When CPIC has nothing under a gene's approved symbol, `search pgx --source cpic` now asks for its older symbols in one request. ARX, which has 11, took 23 seconds and now takes about 2.

### Diseases and phenotypes

- **A disease search lists only the terms of the ontology you search.** `search disease fever` listed the symptom HP:0001945 as a MONDO disease and suggested a command that BioMCP refuses. `get disease HP:0002047` now points to `get phenotype HP:0002047`.
- `get phenotype HP:0001250 synonyms --source monarch` counts 3 synonyms, each with its relationship. It counted 6, because Monarch lists each one twice.

### Trials

- **A trial site count covers the trials that the search lists.** `search trial --condition "multiple myeloma" --exact-condition --intervention bortezomib --exact-term` finds 558 trials, but with `--site-count` it reported none. Both now search the same registered spellings.
- If ClinicalTrials.gov fails on a later page of a long site count, the reply keeps the trials already read, is `partial` and gives both numbers, such as 1,000 of 1,001. This needs a reliable total from an earlier page. Before, the whole count failed.

### Servers that others connect to

- **A call that runs out of time returns the answers that arrived.** The reply is `partial` and names each source that didn't answer in time. If none answered, it is `failed` and still names them. Before, the whole call could end in an error and lose what had arrived. The server allows one extra second to finish the reply; after that, the call can still time out.

### What is different

- Some replies that said `complete` now say `partial`, because something they needed was not read: a drug's other names, a gene name in UniProt, or an older symbol in CPIC. This includes label searches that did find labels. The reply says which part is missing.
- With `--disable-sources uniprot`, `get gene cMYC` still opens MYC but is `partial`, because UniProt's names were not checked.
- A gene name with another spelling, such as cMYC, can take a little longer, because UniProt is asked first.
- A CPIC question now has one time limit for HGNC, UniProt and CPIC together. If HGNC's first download is slow, the reply can be `partial` or `failed` where 1.0.2 waited longer. Once the download has finished, asking again uses the saved copy.
- `get drug "valproic acid" --source fda-drug-recall` is now `absent`. In 1.0.2 it ran out of time and was `failed`.

## 1.0.2 (2026-12-24)

This release fixes answers that came from the wrong record or gave a number without saying what it counted. It removes no command, option or JSON field.

### Drugs

- **The label section you ask for now helps choose the label.** In 1.0.1, `get drug minoxidil label --label-section boxed_warning` opened a skin product that has no boxed warning, although 27 minoxidil labels have one, all for tablets taken by mouth. It now opens the label of an oral tablet and shows the warning. The reply first says how many labels have the section, and which label the name usually opens. When that usual label has the section, it still opens.
- **A count of side-effect reports says how many use the name you typed.** `search adverse-event Injectafer --exact-term` finds 4,740 reports in FAERS, FDA's database of side-effect reports. In 1,695 of them, only the drug names that FDA adds say Injectafer. The reply now adds "3,045 of 4,740 say this name or a longer name." The total is counted as before.
- **A drug recall search puts the recalls that mention the name you typed first.** `search drug Zantac --source fda-drug-recall` finds 112 recalls, and 12 of them mention Zantac. In 1.0.1 none of the 12 was among the first ten. They now come first, and the reply says how many there are, so a newer recall may follow an older one.

### Diseases, variants and cell lines

- **`get disease` opens a disease by its name in MONDO, the disease list BioMCP uses.** `get disease "cystic fibrosis"`, which 1.0.1 refused, now opens MONDO:0009061 and says so. BioMCP doesn't choose when two diseases share a name, as with lupus, or when the name isn't the disease's main one, as with SLE. It offers each disease with the command that opens it.
- `get disease ID prevalence` works without `--source` and without `sync orphadata` first. Other sections that only one source has (`genes`, `phenotypes`, `incidence` and `survival`) don't need `--source` either.
- When a variant name fits two or three records, as in `get variant "MEFV M694V" clinvar`, each one shows the section you asked for. 1.0.1 listed them without it.
- `search gwas --trait diabetes` names all 18 traits with that word, type 2 diabetes among them. 1.0.1 named only three, and type 2 was not one of them. When more than 25 traits match, the reply names 25 and gives the total.
- `get cell-line HeLa` says that it needs an accession, such as CVCL_0030, and gives the search that finds one. The old message blamed a command you hadn't typed.

### For people at a terminal

- With `--format md`, search tables show what the search matched. A LitSense search shows the sentence it found in each paper. A variant row shows the change in the transcript that matched, not those in other transcripts. Several values in one cell are separated by semicolons, so `Carcinoma, Non-Small-Cell Lung` reads as one condition.
- When a source rejects an API key that came from an environment variable, the reply names the variable. 1.0.1 told you to remove a saved key that didn't exist.

### Hosted servers

- A server that renews its own saved copies (`hosted_bundle_refresh`) no longer runs out of memory on GTR, the genetic test registry, and keeps answering while it renews. In 1.0.1 a server with 1,024 MB was killed. A failed renewal is tried again after an hour, not after a full period. The first renewal starts five minutes after the server does, which `hosted_bundle_start_delay_seconds` changes.

### What is slower or different

- Side-effect and drug recall searches send openFDA one more request. A recall page after the first can need up to three, so it can fail where 1.0.1 needed only one. The error offers the same call again.
- Most disease names that 1.0.1 refused now open a disease or offer some. Check scripts that relied on the refusal.
- A `search gwas --trait` that finds no associations but 11 to 50 matching traits is now `absent` with exit code 1. It was `partial` with exit code 0.
- A `get variant` that names a section and fits two or three records sends more requests, because it reads the section for each. Its status can now be `complete`; in 1.0.1 it was `partial`. BioMCP still doesn't choose, and `resolution` still says `candidates`.
- While a server's renewal or `biomcp sync` puts a large copy in place, a question waits up to about three seconds to save its result, and is then answered without saving. The reply says so, and offers the same search again in place of a link to the next page. In 1.0.1 the question could wait until its time limit.

See the [detailed release notes](release/notes.md).

## 1.0.1 (2026-12-23)

This release fixes what new users ran into in 1.0.0. It removes no command, option or JSON field.

### Drug labels

- **A label section name BioMCP doesn't know is no longer reported as missing from the label.** In 1.0.0, `--label-section indications` answered that a label has no indications section. It now reads `indications_and_usage` and says so. A name BioMCP can't place is refused with exit code 2, and `next` lists the label's sections. In a comma-separated list, the known sections still return their text.
- `get drug NAME label` says whether the label it read has a boxed warning section, in the new field `boxed_warning_notice`. If that label has none, or BioMCP can't tell, and there are other labels under the name, it also says that BioMCP did not check them and gives the command that does.

### For people at a terminal

- `biomcp --help` is a short page of plain text. Pipes, files, `--format json` and MCP keep the JSON. An agent that runs commands inside a terminal session adds `--format json`.
- Error lines say what to type, with a real example, and name most of what 1.0 removed.
- With `--format md`, the answer comes first. Search tables have at most eight named columns and list the fields they leave out. Abstracts read as plain words, without the formatting marks 1.0.0 showed. A backslash stays where Markdown would read a character as formatting, as in `HLA-B\*57:01`.
- The installer says when its folder isn't on your `PATH` and prints the line that fixes it for bash, zsh or fish.

### Keys and health

- When NCBI, openFDA, NCI or Semantic Scholar rejects your saved API key, the reply says so and how to check or delete it. NCBI's `reason` is now `rejected` in place of `bad-reply`.
- `biomcp health` says at once that it is checking. A source it had no time to ask is `skipped`, not `failed`, and ClinGen is no longer reported as failed when it works.

### Packages

- The PyPI page says what BioMCP does and how to install it.
- The MCP registry entry also lists the hosted server, https://biomcp.org/mcp.

See the [detailed release notes](release/notes.md).

## 1.0.0 (2026-12-21)

BioMCP 1.0 gives researchers and agents one command grammar for finding biomedical records, reading selected parts of a record, and following the evidence back to its source. It keeps the names `biomcp-cli` and `biomcp` for the package and executable.

### Search, read and page

- Use `search ENTITY` to find records and `get ENTITY ID` to read one. Add section names to request specific data such as a trial's eligibility criteria, a gene's ClinVar counts, or a drug label heading.
- Search returns the source's matches under the stated filters. BioMCP reports which sources answered, which were skipped, and which failed. Follow the returned continuation with its filters intact when a reply offers another page.
- Supported drug searches can include names from the source's drug records. ClinicalTrials.gov variant searches can include other spellings, eligibility text, and, with a gene, codon matches. Use `--exact-term` where supported to keep the query to the supplied wording. Read the source notice to see what was searched.
- Keep searches, record lists and notes with the `saved` commands. Saved searches can report which records changed. Local source bundles are managed with `sync`, and `--offline` uses eligible local data and cached replies.

### What you can read

- **Trials.** Read registry results, participant flow, baseline characteristics, and site-level recruitment status. ClinicalTrials.gov documents can be read by physical PDF page or searched for a phrase.
- **Genes and variants.** Resolve gene names through HGNC. Read ClinGen dosage and validity evidence, ClinVar assertions, and gnomAD allele counts with the named dataset and assembly. Separate normalization services retain their own answers.
- **Drugs and safety.** Read FDA applications, label headings and excerpts, market entries, and DDInter interaction pairs. Drugs@FDA generic-name lookups can find applications filed under a salt or ester and explain the match. Label excerpt continuations preserve the selected section and text. FAERS searches explain the names and report scope they counted. A suspect-drug query that exceeds the supported candidate cap reports that limit instead of presenting it as an empty result.
- **Diagnostics and literature.** Search FDA clearance and companion diagnostic records and NCBI's Genetic Testing Registry. Article commands separate full text, supplements, citations, references, and PDF saves. The publisher's access and reuse terms still apply.

### CLI, MCP and migration

- JSON is now the CLI default. Use `--format md` for Markdown. Update scripts to read the advertised schema, reply status, source outcomes and result. Copy command arrays as separate arguments.
- A plain `biomcp serve` lists two tools: `search_tools` finds a tool and loads its inputs, and `call_tool` runs it. Use `--catalog full` to list every typed tool, or `--tool-mode single` to keep the `biomcp` tool with `search` and `fetch`. Run `biomcp mcp-config` to regenerate client configuration. Use `biomcp serve --http [ADDR]` for HTTP MCP.
- Replace the old batch wrappers with `get ENTITY` and several IDs. Replace `--no-cache` with `--fresh`, bundle-first synchronization with `sync SOURCE`, and cache cleaning with `store clean`.
- Global discovery, charts, local study analytics and self-update commands were removed. Use your package manager for updates.

See the [0.9 to 1.0 command map](docs/upgrade.md#commands), [configuration guide](docs/configuration.md), and [detailed release notes](release/notes.md).
