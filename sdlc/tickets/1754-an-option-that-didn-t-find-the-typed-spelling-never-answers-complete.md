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

**Done: the one rule.** `settle_search` in `crates/biomcp-query/src/status.rs`, called once in `crates/biomcp-query/src/run.rs` beside the rule for reads. Each search says beside its own fields which options take a source's words (`source_words` in the six query files of `biomcp-types`); the rule holds no list. It fires only when the total is 0 and the source answered: the reply turns `partial`, one notice names the options and the typed words, and `incomplete` points at `/page/total`. Marked are the options this ticket names: `--disease` (cell lines), `--reaction`, `--classification`, `--review-status`, `--organization`, `--investigator`, `--indication`, `--trait`.

**Not done, because each is one change per option** (the brief says to stop there, so that they are cut smaller):

- ClinVar refusing a word outside its list. ClinVar's own reply already names the phrase it doesn't know (`errorlist.phrasesnotfound`: `clinsig p[prop]`, `3 stars[rvst]`), which would tell a wrong word from a true zero without a list kept by hand. Its schema (`ClinVar_VCV.xsd`, 2.6) lists the nine review statuses; it lists no classifications.
- Reading a name with a comma, a hyphen or another letter case (`Janne, Pasi`, `Dana Farber`).
- Words offered from the source, beyond what FAERS and the GWAS Catalog offer today. Cellosaurus and RePORTER were not asked for near words.
- `search article --variant Gly12Cys` (36 papers, `G12C` 2,172): not a zero, so the rule doesn't see it.
- The other options the list below calls "source's words" are not marked yet.

**What the rule can't tell apart:** a word the source spells another way and a true zero. `search variant --gene TP53 --classification pathogenic --review-status "practice guideline" --source clinvar` is a true zero of two right words and is now `partial` with the notice. The same holds for a reaction on a drug without reports. `search gwas --trait` with an unknown label was `absent` with exit code 1 and is `partial` with exit code 0; the ticket's Change asks for it, and two earlier cases expected `absent`.

**Each example, before and after** (live, January 1, 2027; scripts and replies in the evidence folder of this ticket): `cell-line --disease "lung cancer"` and `"skin cancer"`, `adverse-event ibuprofen --reaction diarrhea`, `anemia` and `"heart attack"`, `variant --gene BRCA1 --classification P`, `"class 5"`, `LP` and `--review-status "3 stars"`, `grant --organization "Dana Farber"`, `grant --investigator "Janne, Pasi"`, `drug --indication "skin cancer" --source ema`: 0 and `complete` before, 0 and `partial` with the notice after. `gwas --trait "type 2 diabetes"`: `absent` before, `partial` after, the three similar traits still offered, and the offered call `--trait-id MONDO_0005148` finds 9,656. Melanoma 3,362, Diarrhoea 26,718, pathogenic 4,400, reviewed by expert panel 2,243, DANA-FARBER 13,023, Pasi Janne 70, EMA melanoma 21: the same before and after, `complete`, no notice.

**A whole source per option, each of the source's own values typed back:**

| Source's values | Find themselves, `complete`, no notice | Not |
|---|---|---|
| Cellosaurus 57: 2,608 NCIt disease names of 80,211 lines | 2,608, each with at least as many lines as carry the name | 0 |
| FAERS: the 500 most reported reaction terms, with ibuprofen | 498 | 2 fail with `bad-reply`, before and after: DRUG EXPOSURE DURING PREGNANCY, PHARMACEUTICAL PRODUCT COMPLAINT |
| NIH RePORTER: 200 organizations and 200 investigators from its own rows | 200 and 200 | 0 |
| ClinVar: the 8 review statuses of BRCA1's 16,170 records | 8 | 0 |
| ClinVar: the 13 classifications of those records | 9 | 4 find nothing: Pathogenic/Likely pathogenic (229 records), Benign/Likely benign (95), no classification for the single variant (3), no classifications from unflagged records (1). They were 0 and `complete`, and are 0 and `partial` now |

Cases: `tests/cases/search/typed-spelling.yaml` (five recorded zeros, red on the base: `complete`). Changed expectations, because the rule changes them: the unknown investigator in `grant/search.yaml`, the unlisted indication in `drug/indication.yaml`, the two GWAS trait cases, and the runner checks `faers_names/combinations.rs` and `drug_name_load/empty.rs`.

Found on the way, not mended here: the two FAERS terms above; `search trial --arms-for` with an unknown name returns every trial.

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
- `search trial`: source's words: --acronym, --arms-for, --condition, --facility, --sponsor; refused by a list or a checked form: --biomarker-code, --biomarker-use, --condition-id, --country, --id, --phase, --sex, --source, --sponsor-role, --sponsor-type, --status, --study-type, --updated-since, --updated-until; looked up first: --drug-stages, --gene, --intervention; free text: --criteria, --keyword, --official-title, --query, --variant, --why-stopped; numbers, switches, pages: --age, --count-only, --distance, --drugs, --exact-condition, --exact-term, --has-results, --lat, --limit, --lon, --next-page, --offset, --site-count.
- `search article`: source's words: --affiliation, --author, --journal; refused by a list or a checked form: --retracted, --since, --sort, --source, --type, --until; looked up first: --drug, --gene; free text: --disease, --text, --variant; numbers, switches, pages: --exact-term, --license-lookup, --limit, --no-access-lookup, --no-preprints, --offset, --open-access, --pool.
- `search gene`: refused by a list or a checked form: --band, --locus-group, --region; free text: --query; numbers, switches, pages: --limit, --offset, --regions-only.

What a zero looks like today, measured on this branch's base with made-up or everyday spellings: `complete` with total 0 for every "source's words" option tried (`--species`, recall `--firm` and `--status`, `--applicant`, `--company`, `--target`, openFDA `--indication`, FDA CDx `--biomarker` and `--regimen-partner`, WHO `--marker` and `--manufacturer`, MyVariant `--condition` and `--review-status`, `--acronym`, `--sponsor`, `--facility`, `--condition`, `--affiliation`), except `--mutation` (`partial`, done earlier), `--trait` (`absent`, with similar traits offered) and `--arms-for` (an unknown name returns every trial, 618,020: its own fault, not this rule's). `search drug --mechanism-of-action` is not refused by a list on openFDA labels, as the ticket's measurement suggested: it finds 41 labels for "JAK inhibitor". `search biomarker` and `search organization` need a key and were not measured.
