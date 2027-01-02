# 1754 — An option that didn't find the typed spelling never answers complete

Status: OPEN.

Milestone: 1.1
Reader: yes, because a search that answers 0 and `complete` for an everyday spelling tells a doctor there is nothing where the source has thousands.

Worth: A, wrong since before 1.0.4.
Files: the place where a search reply gets its status in `crates/biomcp-query/`, the options named below, cases

## Outcome

A search never answers 0 with `complete` when an option took a word that its source doesn't spell that way. It says that the option takes the source's own spelling, and names words that the source has where the source gives them.

## Problem

Read on December 31, 2026, the same in 1.0.4 and on main. Each call answers 0, `complete`:

| Option | Typed | The source's spelling | Finds |
|---|---|---|---|
| `search cell-line --disease` | lung cancer, skin cancer | Melanoma | 3,362 |
| `search adverse-event --reaction` (ibuprofen) | diarrhea, anemia, heart attack | Diarrhoea, Anaemia, Myocardial infarction | 26,718, 12,920, 4,606 |
| `search variant --classification` (BRCA1) | P, class 5, LP | pathogenic, likely pathogenic | 4,400, 580 |
| `search variant --review-status` | 3 stars | reviewed by expert panel | 2,243 |
| `search grant --organization` | Dana Farber | DANA-FARBER | 13,023 |
| `search grant --investigator` | Janne, Pasi | Pasi Janne | 70 |
| `search drug --indication` (EMA) | skin cancer | melanoma | 21 |

`search gwas --trait "type 2 diabetes"` answers `absent`; `type 2 diabetes mellitus` has 9,656 rows. `search article --gene KRAS --variant Gly12Cys` finds 36 papers, `G12C` 2,172, and doesn't say that the other spelling finds more.

## Change

One rule at the place where a reply gets its status, not one per option:

- When an option that is matched against a source's own words finds nothing, the reply is `partial`, says which option took the word as the source spells it, and offers words the source has, when the source gives them (its own list of values, its own search for near words). The offered calls are true when followed.
- Where the source publishes a closed list of values (ClinVar's classifications and review statuses), a word outside the list is refused with the list, as `search study --cancer-type` does today.
- Where one spelling has only one meaning by a parser we have (a name with its comma, a hyphen, letter case), it is read, and the reply says how.
- Which options are "matched against a source's own words" is stated where the option is defined, not in a list kept elsewhere. No list of everyday words, no synonyms typed by hand: "skin cancer" is not turned into melanoma; the reply says the word wasn't found as spelled.

Not in this ticket: `--mutation` (done), `BRCA1/2` (the marker ticket), the choice of an ontology to translate everyday disease names.

## Proof

- Red first: each row of the table.
- A whole source per option: every value the source lists for the option finds itself, unchanged from today (no right answer gets a warning): ClinVar's classifications and review statuses, every Cellosaurus disease name in the copy, every reaction term among the 500 most reported, 200 organisations and investigators from NIH's own rows.
- Every search option of every command is looked at once: a list in the ticket of which are matched against a source's words, which are refused by a list already, which are free text; none left unsaid.
- No reply loses a field; `make compatibility-check` passes.

## Where this stands

Said back before the code: a search that finds nothing while one of its options took a word in the source's own spelling answers `partial`, names that option and the typed word, and keeps the calls it offers today. Nothing gets deleted. Proof: the rows of the table above, recorded, answer `complete` (or `absent`) before and `partial` after, and the source's own values still find themselves with no new notice.

**Done: one rule in two halves.** `settle_search` in `crates/biomcp-query/src/status.rs`, called once in `crates/biomcp-query/src/run.rs` beside the rule for reads. It acts only when the total is 0 and the source answered.

1. Each search says beside its own fields which options take a source's words, and how the source can be asked about the word (`source_words` and `WordCheck` in the six query files of `biomcp-types`); the rule holds no list.
2. The rule asks the source whether it knows the typed word at all. If it does, the zero is true: `complete`, no notice. If it doesn't, or can't say, the reply is `partial`, one notice names the options and words the source doesn't know, and `incomplete` points at `/page/total`.

| Option | Which source states that it knows the word |
|---|---|
| `search cell-line --disease` | Cellosaurus, searched once more for the disease alone |
| `search grant --organization`, `--investigator` | RePORTER, searched once more for the name alone |
| `search drug --indication` | the chosen drug source (EMA, openFDA labels), searched once more for the indication alone |
| `search adverse-event --reaction` | FAERS: one count of the reports under the reaction, whatever the drug |
| `search variant --classification`, `--review-status` with `--source clinvar` | ClinVar's own reply, which names a phrase it has in no index (`errorlist.phrasesnotfound`, ending `[prop]` or `[rvst]`) |
| `search variant --review-status` through MyVariant | nobody: MyVariant needs a protein or a region beside it, so such a zero stays `partial` |
| `search gwas --trait` | the GWAS Catalog's trait labels, which the search looks up already |

The extra request is sent only after a zero, within what is left of the command's time, and through the same pacing as every other request. A request that fails or finds nothing leaves the reply `partial`. A search that was the word alone asks nothing more: its zero is the source's answer.

**Not in this ticket** (they become their own): reading a name with a comma, a hyphen or another letter case (`Janne, Pasi`, `Dana Farber`); words offered from the source beyond what FAERS and the GWAS Catalog offer today; `search article --variant Gly12Cys` (36 papers, `G12C` 2,172: not a zero, so the rule doesn't see it). The other options that the list below calls "source's words" stay unmarked in this ticket.

**ClinVar's own classifications that find nothing.** Four of the 13 classifications ClinVar gives BRCA1's records find nothing when typed back. ClinVar says of each that it doesn't know the phrase, so they are `partial` with the notice, and no false zero of ours:

- `Pathogenic/Likely pathogenic` (229 records) and `Benign/Likely benign` (95): ClinVar indexes no such property. It finds exactly these records as `"clinsig pathogenic"[prop] AND "clinsig likely pathogenic"[prop]` (229) and the same for benign (95). Not mended here: splitting a value at its slash is a reading rule of ours that no source states, and `--classification pathogenic` already includes them (4,400).
- `no classification for the single variant` (3) and `no classifications from unflagged records` (1): ClinVar writes these review statuses into the classification field. Under `--review-status` they find their 3 and 1 records.

**`search gwas --trait`** with a label the catalog doesn't have was `absent` with exit code 1 and is `partial` with exit code 0; the ticket's Change asks for it, and two earlier cases expected `absent`.

Two steps of `tests/cases/drug/ema-flags-and-disease.yaml` expected `complete` for a zero under an EMA indication (`ALS` and a made-up syndrome). They now expect `partial`, as the table's EMA row asks.

**Proof.** `tests/cases/search/typed-spelling.yaml`, from recorded replies: an unknown word answers `partial` for the Cellosaurus disease, the RePORTER organization and investigator, the ClinVar classification and review status, the FAERS reaction and the label indication; a true zero of a word the source knows stays `complete` with no new notice for Cellosaurus (Melanoma in zebrafish), ClinVar (TP53, pathogenic, practice guideline), FAERS (Diarrhoea for a made-up drug) and the labels (melanoma for a made-up product). Two true zeros are proven live only, on 2027-01-02:

- `search grant --investigator "Pasi Janne" --organization "WISTAR INSTITUTE"` stays `complete`. It is no case because a RePORTER reply explains nothing about an empty page, and the case runner refuses a complete empty result whose explanation isn't asserted.
- `search gwas --trait` with a known label and a second filter: the GWAS Catalog answered no trait search in time that day. The unknown label is covered by `tests/cases/gwas/trait-empty.yaml`.

Whole sources, live, with the new build: every one of Cellosaurus's 2,608 NCIt disease names finds itself (`complete`, no notice); 200 of 200 RePORTER organizations and 200 of 200 investigators; 498 of FAERS's 500 most reported reactions (the other two fail as before, below); ClinVar's 8 review statuses and 9 of its 13 classifications for BRCA1 (the other four above).

**Found on the way, not mended here:**

- `search trial --arms-for` is no filter: it only picks which arms each trial shows. `--arms-for zzmab` and `--arms-for pembrolizumab` alone both answer `complete` with all 618,020 trials on ClinicalTrials.gov. The reply doesn't say that the option narrows nothing; it should.
- `search adverse-event ibuprofen --exact-term --reaction "DRUG EXPOSURE DURING PREGNANCY" --limit 1` and the same with `"PHARMACEUTICAL PRODUCT COMPLAINT"` fail with `bad-reply`, before and after this ticket.

### Every search option, looked at once

From `crates/biomcp-types/schemas/request.json`, the program's own definitions, January 1, 2027: 257 options in 20 commands. "Source's words" means the source compares the typed value with a name or a term that it assigns itself, and BioMCP asks no naming source first. "Looked up first" means BioMCP asks a naming source (HGNC for a gene, the drug sources for a drug) and the reply says when that source knows no such name. "Free text" means words looked for in prose or in several fields, where nothing found means the words aren't there.

- `search biomarker`: source's words: --name; refused by a list or a checked form: --source; numbers, switches, pages: --limit, --offset, --pool.
- `search organization`: source's words: --city, --country, --family, --name, --postal-code, --state; refused by a list or a checked form: --source; numbers, switches, pages: --distance, --lat, --limit, --lon, --offset, --pool.
- `search grant`: source's words: --investigator, --organization; free text: --query; numbers, switches, pages: --fiscal-year, --investigator-id, --limit, --offset.
- `search author`: refused by a list or a checked form: --source; free text: --query; numbers, switches, pages: --limit, --offset, --pool.
- `search cell-line`: source's words: --disease, --mutation, --species; refused by a list or a checked form: --protein; looked up first: --gene; free text: --query; numbers, switches, pages: --exclude-derived, --limit, --offset.
- `search gwas`: source's words: --trait; refused by a list or a checked form: --order, --pubmed, --study, --trait-id, --variant; looked up first: --gene; numbers, switches, pages: --extended-geneset, --include-child-traits, --limit, --offset, --p-value, --pool, --studies.
- `search protein`: looked up first: --gene; free text: --query; numbers, switches, pages: --limit, --offset, --pool, --reviewed.
- `search phenotype`: refused by a list or a checked form: --group, --metric, --search-mode, --source; free text: --text; numbers, switches, pages: --limit, --offset.
- `search pathway`: refused by a list or a checked form: --source; looked up first: --gene; free text: --query; numbers, switches, pages: --fresh, --limit, --offset, --pool, --top-level.
- `search study`: refused by a list or a checked form: --cancer-type; free text: --text; numbers, switches, pages: --limit, --offset, --pool.
- `search pgx`: source's words: --cpic-level; refused by a list or a checked form: --gene, --source, --variant; looked up first: --drug; numbers, switches, pages: --limit, --offset.
- `search diagnostic`: source's words: --biomarker, --classification-name, --condition, --firm, --manufacturer, --marker, --name, --product-code, --regimen-partner; refused by a list or a checked form: --aggregate, --classification, --condition-id, --date-from, --date-to, --decision-from, --decision-to, --device-id, --drug-application, --gene-id, --initiated-from, --initiated-to, --prequalified-from, --prequalified-to, --sort, --source, --type; looked up first: --gene; free text: --intended-use; numbers, switches, pages: --bundle-revision, --limit, --offset.
- `search adverse-event`: source's words: --manufacturer, --problem, --product-code, --reaction; refused by a list or a checked form: --aggregate, --drug-role, --event-type, --received-from, --received-to, --section, --serious, --sort, --source; looked up first: --drug, --text; numbers, switches, pages: --exact-term, --limit, --name-snapshot, --offset, --snapshot.
- `search disease`: refused by a list or a checked form: --hpo-release, --ontology, --phenotype, --source; free text: --text; numbers, switches, pages: --limit, --offset.
- `search drug`: source's words: --applicant, --company, --device, --firm, --indication, --mechanism-of-action, --status, --strength, --target, --therapeutic-area; refused by a list or a checked form: --application-type, --approved-from, --approved-to, --classification, --initiated-from, --initiated-to, --name-selector, --prequalified-from, --prequalified-to, --sort, --source; free text: --query, --reason; numbers, switches, pages: --exact-term, --limit, --name-snapshot, --next-page, --novel-drugs, --offset, --presentations.
- `search variant`: source's words: --classification, --condition, --review-status; refused by a list or a checked form: --build, --coding, --gene, --has, --protein, --region, --source; free text: --query; numbers, switches, pages: --limit, --offset.
- `search trial`: source's words: --acronym, --condition, --facility, --sponsor; picks which arms are shown, no filter: --arms-for; refused by a list or a checked form: --biomarker-code, --biomarker-use, --condition-id, --country, --id, --phase, --sex, --source, --sponsor-role, --sponsor-type, --status, --study-type, --updated-since, --updated-until; looked up first: --drug-stages, --gene, --intervention; free text: --criteria, --keyword, --official-title, --query, --variant, --why-stopped; numbers, switches, pages: --age, --count-only, --distance, --drugs, --exact-condition, --exact-term, --has-results, --lat, --limit, --lon, --next-page, --offset, --site-count.
- `search article`: source's words: --affiliation, --author, --journal; refused by a list or a checked form: --retracted, --since, --sort, --source, --type, --until; looked up first: --drug, --gene; free text: --disease, --text, --variant; numbers, switches, pages: --exact-term, --license-lookup, --limit, --no-access-lookup, --no-preprints, --offset, --open-access, --pool.
- `search gene`: refused by a list or a checked form: --band, --locus-group, --region; free text: --query; numbers, switches, pages: --limit, --offset, --regions-only.

What a zero looks like today, measured on this branch's base with made-up or everyday spellings: `complete` with total 0 for every "source's words" option tried (`--species`, recall `--firm` and `--status`, `--applicant`, `--company`, `--target`, openFDA `--indication`, FDA CDx `--biomarker` and `--regimen-partner`, WHO `--marker` and `--manufacturer`, MyVariant `--condition` and `--review-status`, `--acronym`, `--sponsor`, `--facility`, `--condition`, `--affiliation`), except `--mutation` (`partial`, done earlier), `--trait` (`absent`, with similar traits offered) and `--arms-for`, which is no filter (any name alone returns all 618,020 trials). `search drug --mechanism-of-action` is not refused by a list on openFDA labels, as the ticket's measurement suggested: it finds 41 labels for "JAK inhibitor". `search biomarker` and `search organization` need a key and were not measured.
