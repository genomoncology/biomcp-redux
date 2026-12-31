# 1726 — A gene given by its number is searched at Europe PMC by its symbol

Status: COMPLETE.
Landed: 617aabab9c5ddbcd900f55b7cc2c6ddffeeac76b

Milestone: 1.1

## Problem

A gene may be given by its number, and at Europe PMC that number is searched as a word. Measured on December 30, 2026, `search article resistance --gene … --since 2026-12`:

| Gene as given | PubMed | Europe PMC |
|---|---|---|
| `KRAS` | 77 | 319 |
| `HGNC:6407` | 77 | 0 |
| `ENSG00000133703` | 77 | 0 |
| `3845` | 77 | 3, about something else |

All answers say `complete`. The gene is looked up only when PubMed, LitVar or PubTator is asked too (`article/term.rs`), and `europepmc/query.rs` sends what was typed.

## The rule

**A gene given by its number is searched at Europe PMC by its approved symbol, and the reply says so. A gene given as a word is searched as it was typed.** The second half matters: `HER2` finds 385 papers there and `ERBB2` 106, so a word must not be exchanged.

## Proof

- Fails first: the three numbers of KRAS find what `KRAS` finds, with one sentence that names the symbol.
- `HER2`, `ERBB2` and `KRAS` send the same words as today and need no lookup.
- A number that no gene has: refused as at PubMed, never 0 with `complete`.
- If the gene can't be looked up, the reply says that this source wasn't searched.
- The other places that take a gene for a source that reads only words: say for each whether it has the same fault.

## Where this stands

Done:
- Resolved gene numbers (`HGNC:`, `ENSG`, Entrez ID) through the existing `gene::get::search_identity` lookup in `crates/biomcp-query/src/article/term.rs` when Europe PMC is searched and enabled; left gene words (`KRAS`, `HER2`, `ERBB2`) unchanged with no HGNC lookup.
- Sent the approved symbol to Europe PMC in `crates/biomcp-adapters/src/europepmc/query.rs` (wired through `crates/biomcp-query/src/article/sources.rs`) with one notice naming the symbol; skipped Europe PMC with a notice when HGNC fails, is disabled, cannot read a row, matches multiple genes, or finds no current gene.
- Added recorded CLI and MCP cases (`tests/cases/article/search/europepmc-gene-id.yaml`, `tests/replies/article/search/europepmc-gene-id/`) and HGNC-failure library tests (`crates/biomcp-query/tests/article_search.rs`). Verified RED before the fix, GREEN after, plus `fmt`, `clippy`, `ratchets`, `biomcp-adapters` and `biomcp-query` tests, `compatibility-check`, `schema-check`, `gen-reference.mjs --check`, live after-fix checks, `secrets.py`, and `public-scan`.
- What gets deleted: nothing. No hand-coded exceptions or special cases were needed.
- Not proved here: the full `cases` suite and landing gate (left to landing). Assumed no changes to `semantic-scholar`, `litsense`, or `cell-line` (listed below, outside ticket scope).

### Audit of other places that take a gene

- `search article --source semantic-scholar`: **same fault.** Accepts `GeneInput`, skips `article/term.rs` lookup when searched alone, and sends `query.gene()` verbatim as words (`semantic_scholar/query.rs:10`).
- `search article --source litsense`: **same fault.** Accepts `GeneInput`, skips `article/term.rs` lookup when searched alone, and sends `query.gene()` verbatim as words (`litsense/mod.rs:245`); measured live on Dec 30, 2026: `--gene HGNC:6407 resistance` sent `"HGNC:6407 resistance"` and returned 91 unrelated papers vs 71 for `KRAS`.
- `search cell-line --gene` (Cellosaurus): **same fault for Entrez IDs and HGNC IDs.** Accepts free `Text` and sends `var:"<gene>"` (`cellosaurus/mod.rs:130`), only calling HGNC `run_named` when `gene.parse::<GeneSymbol>().is_ok()` (`cell_line/mod.rs:20`). Measured live: `--gene 3845` skipped HGNC and returned 0 with `complete`; `--gene HGNC:6407` skipped HGNC and returned 5,591 vs 5,688 for `KRAS`; `--gene ENSG00000133703` parsed as `GeneSymbol`, resolved to `KRAS` (5,688), but emitted an inaccurate notice (`"ENSG00000133703 is another letter case of the HGNC symbol KRAS"` because `gene/resolve.rs:264` falls through on `MatchKind::EnsemblId`).
- `search trial --gene` (ClinicalTrials.gov): **no fault.** Accepts `GeneInput` and always resolves via `gene::get::search_identity` before querying (`trial.rs:486`). NCI refuses `--gene`.
- `search article --source pubmed`, `litvar`, `pubtator`: **no fault.** Always resolve `GeneInput` via `article/term.rs`.
- `search pathway --gene` (Reactome): **no fault.** Structured ID lookup via HGNC (`pathway/gene.rs`); WikiPathways refuses `--gene`.
- `get study --gene` (cBioPortal): **no word-only fault.** Structured `/genes/{selector}` endpoint; accepts Entrez IDs directly, resolves `ENSG...` via HGNC, and returns `absent` (404) for `HGNC:6407` rather than 0 with `complete`.
- `search variant --gene`, `variant recurrence`, `search diagnostic --gene` (GTR), `search gwas --gene`, `search protein --gene` (UniProt), `search pgx --gene`, `get pgx`: **no fault.** All use structured gene fields and `GeneSymbol` validation (refusing `HGNC:` and digits as usage errors; `ENSG...` is resolved via HGNC `lookup_name`).
