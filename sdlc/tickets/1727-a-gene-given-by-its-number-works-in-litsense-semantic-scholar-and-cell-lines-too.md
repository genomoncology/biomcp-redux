# 1727 — A gene given by its number works in LitSense, Semantic Scholar and cell lines too

Status: COMPLETE.
Landed: 678229c730110970083d5560c9c0e60fe5d70b14

Milestone: 1.1

## Problem

A gene may be given by its number: `HGNC:6407`, `ENSG00000133703` or `3845` for KRAS. 1726 made that work at Europe PMC. Three other searches send the number on as a word and say `complete` (tried December 30, 2026):

| Search | `--gene KRAS` | By number |
|---|---|---|
| `search article --source litsense` | 85 papers about KRAS | `HGNC:6407`: 93 other papers |
| `search article --source semantic-scholar` | 54,386 | `3845`: 723 papers that contain the number |
| `search cell-line` | 5,688 cell lines | `3845`: 0; `HGNC:6407`: 5,591 |

And `search cell-line --gene ENSG00000133703` finds the right lines but explains them wrongly: "ENSG00000133703 is another letter case of the HGNC symbol KRAS".

## The rule

**A gene given by its number is searched by its approved symbol in every search that sends words, and the reply says so.** The same lookup, the same sentence and the same behavior when HGNC can't answer as in 1726. A gene given as a word is sent as typed, without a lookup that isn't made today.

## Proof

- Fails first: the three kinds of number find what `KRAS` finds in each of the three searches.
- Fails first: for `ENSG00000133703` the sentence says that it is Ensembl's number of KRAS, not another letter case.
- A number without a current gene: the source isn't searched and the reply says so; never 0 with `complete`.
- Unchanged to the letter: `KRAS`, `HER2` and `ERBB2` in all three; PubMed, PubTator, LitVar and Europe PMC.
- One test over all searches that take a gene, so that a new source can't send a number on unnoticed.

## Where this stands

- Implemented: moved 1726's gene-number lookup, sentence, and skip rule to one shared module (`crates/biomcp-query/src/gene/number.rs`), added `GeneInput::is_number`, `GeneInput::parse_number`, and `ArticleSearch::word_gene` in `biomcp-types`, wired Europe PMC, LitSense, Semantic Scholar, and `search cell-line` through the shared rule, and updated `gene::resolve::name_fact` so `MatchKind::EnsemblId`/`HgncId`/`EntrezId` report their ID kind instead of `"another letter case"`. Kept `CellLineSearchCommand.gene` as `Text` so `cell-line-search-command/1` and `cell-line-filtered-page/4` stay 1.0.0 schema-compatible and cell-line words like `MGI:96680` remain unchanged.
- Deleted: the Europe PMC-only copies of gene-number lookup, skip, and sentence logic in `crates/biomcp-query/src/article/term.rs` and `crates/biomcp-adapters/src/europepmc/query.rs`.
- Proved: red-then-green CLI/MCP replay cases (`litsense-gene-id.yaml`, `semantic-scholar-gene-id.yaml`, `cell-line/gene-id.yaml`), `biomcp-query` offline/unreadable-HGNC and `name_fact` integration tests, schema-driven sweep `gene-search/all-gene-searches-handle-numbers` across every gene-taking search command and source, `fmt`, `clippy`, `ratchets`, `biomcp-types`/`biomcp-adapters`/`biomcp-query` tests, `compatibility-check`, `schema-check`, `docs-generate`, `reference-check`, `site/scripts/gen-reference.mjs --check`, and live before/after checks on all three searches.

