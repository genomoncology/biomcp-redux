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

Round 3, January 2, 2027. The reader's rows showed that round 2 was wrong: the source has "lung cancer" somewhere, and still lists pembrolizumab under "non-small cell lung carcinoma". So nothing asks any more whether the source knows the word.

**The rule.** `settle_search` in `crates/biomcp-query/src/status.rs`, called once in `run.rs`, acts on a search with total 0 that its source answered:

1. Under an option that is compared with the source's own words, the reply is `partial`, one notice names every such option with its words and says that the source may file the same thing under other words, and `incomplete` points at `/page/total`.
2. It stays `complete` only when every such value is, whole and in any letter case, on a list that the source itself keeps. None of these lists is typed in by us:

| Option | Who states that the value is on the list |
|---|---|
| `search adverse-event --reaction` (FAERS) | openFDA's exact reaction field, one count after a zero: Diarrhoea is a term; diarrhea, itching (only inside "Itching scar"), numbness and blood clot are not |
| `search variant --classification`, `--review-status` with `--source clinvar` | ClinVar's own reply, which names a phrase that its index doesn't have |
| `search variant --review-status` through MyVariant | ClinVar's review statuses as `biodata::ReviewStatus` already parses them |

Each search states its options beside its definition (`SOURCE_WORDS`, 11 searches, 48 options). The test `every_text_option_states_whether_it_takes_the_sources_words` walks the program's own schema and fails on a text option that is neither stated nor named with a reason.

**Left for a smaller ticket: refusing an unknown ClinVar term with the list.** ClinVar serves no list of its classification properties (EInfo gives only their number, 82 for all properties), so the list for `--classification` could only be typed in. And `biodata::ReviewStatus` lacks "no classification for the single variant" and "no classifications from unflagged records", which find 3 and 1 BRCA1 records, so a refusal from it would take away right answers. Until then such a zero is `partial` with the notice.

**What follows on a zero stays.** Two places looked for the word `complete`: the chat tools' note "found N trials without the place filter", and `saved changed`, which would have refused every saved search with no hits. Both now read a counted zero (`counted` in `crates/biomcp/src/incomplete.rs`). A MyVariant zero now shows its count 0 on the source row.

**`search gwas --trait`** with a label the catalog doesn't have was `absent` with exit code 1 and is `partial` with exit code 0.

**Not in this ticket**: reading a name with a comma, a hyphen or another letter case (`Janne, Pasi`, `Dana Farber`); words offered from the source; a count above zero that misses other spellings (`search article --variant Gly12Cys`: 36 papers, `G12C` 2,172); `search pgx --cpic-level Z`, a letter level whose zero has no total and stays `complete`.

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
