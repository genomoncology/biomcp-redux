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
