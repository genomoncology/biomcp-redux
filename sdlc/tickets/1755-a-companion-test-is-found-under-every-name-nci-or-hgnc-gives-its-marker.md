# 1755 — A companion test is found under every name NCI or HGNC gives its marker

Status: OPEN.

Milestone: 1.1
Reader: yes, because a companion-test search that answers 0 and `complete` tells a doctor no test is approved for a marker that FDA lists.

Worth: A, wrong in 1.0.4.
Files: `crates/biomcp-adapters/src/fda_cdx/{biomarker,search}.rs`, `crates/biomcp-adapters/src/ncit/gene.rs`, `crates/biomcp-query/src/diagnostic/companion.rs`, `word_lists.txt`, cases

## Outcome

`search diagnostic --source fda-cdx --biomarker NAME` finds FDA's rows for a marker under every name that HGNC or the NCI Thesaurus gives it, and never answers 0 with `complete` for a name it couldn't match.

## Problem

`MSI High`, `Claudin 18.2`, `HER-2`, `PDL1`, `CD274`, `c-Met` and `BRCA1/2` answer 0 and `complete`. Three spellings are typed by hand in `biomarker.rs`. For a gene, main finds the other names and only offers them as next searches (ruling 1430). Some offers are wrong: `TBXT` offers "T", `PPIB` offers "B".

## Change

1. The typed wording is always searched, as today. Case, hyphens and spaces don't count: MAGEA4 is MAGE-A4.
2. A gene (read as `get gene` does) is also searched under its HGNC symbol, and under those of its HGNC names that NCI also gives the gene's protein.
3. Otherwise, NCI's exact-name search. Every concept found leads to one gene: as 2. A gene group: its genes, only when FDA prints all of them, and the reply names them. Exactly one other concept: its names, except any that a second NCI concept carries.
4. No row found under any of these names: `partial`, "not matched", and the markers that FDA prints. FDA's cell is free text, so no source can prove that a marker is missing.
5. HGNC or NCI unread: `partial`, with the rows found so far.

Deciding fields: HGNC `symbol`, `prev_symbol`, `alias_symbol` (CC0). NCI Thesaurus (CC BY 4.0) `synonyms`, `HGNC_ID` (P369), `Gene_Product_Encoded_By_Gene` (R54), and `children` for a group. The reply names the spellings that it searched. This overrides 1430: rows are included and no longer offered.

**Goes:** `SHORTHANDS` and its register line, `biomarker_notice`, and in `companion.rs` the loop `offer` with `message`. `ncit/gene.rs::genes_named` already joins names to genes: use it. The code must end shorter than main. **Stays:** `NOT` and `negated` (ticket "companion tests by partner drug"), `pivots`, `whole`. **From branch 01b56c24cb** keep the idea, the loose hyphens and the printed-marker list in a partial reply. Drop its `marker.rs` (210 lines), its one-request-per-spelling checks and its offers: 1,032 of its 1,718 names were found and not searched, and its last edits never compiled.

**Cost:** one or two NCI requests, 0.1 to 2 s each as timed on January 2; none when HGNC settles a name that FDA prints.

## Whole source: FDA's 246 rows, 237 with a marker, asked under 1,563 names

- 1,022 names find more rows than their own wording, 0 find fewer. Names with 0 rows: 1,376 before, 356 after, and those are `partial`.
- By source: 784 through an NCI gene, 180 through HGNC, 58 through one other NCI concept.
- Wrong joins that the rule refuses: HGNC's own aliases HRD (TBCE), MSS (SIL1), B, NOT, T and Met (SLTM); and "HPV18" to Claudin 18, "Andorra" to "and".
- All 22 joins through other concepts were read. Useful: MSI-H, MSS, pMMR, MRD, HBV, ctDNA, Philadelphia chromosome, ITD. Harmless: "Antibody", "Surface", "Chromosome", which find that word in the cell. Doubtful: a disease name that NCI gives a gene record (RALD finds KRAS, ALPS4 finds NRAS).
- Worse than today: no rows are lost. TMB-H, MMR deficient, NTRK, TRK and RAS go from 0 `complete` to 0 `partial` with FDA's list, not to rows: two NCI concepts, or a group that FDA doesn't print whole.

## Proof

Red first. Each is `biomcp search diagnostic --source fda-cdx --biomarker NAME`, run on main January 2; every answer today is `complete`.

| Name | Today | Right | Where |
|---|---|---|---|
| MSI High | 0 | 6 | NCI C36493 |
| Claudin 18.2 | 0 | 1 | NCI C150412, gene CLDN18 |
| HER-2; HER2 | 0; 35 | 37; 37 | HGNC ERBB2 |
| CD274; PDL1 | 0; 0 | 15; 15 | HGNC CD274 |
| HER1 | 30 | 33 | NCI C17068, gene EGFR |
| c-Met | 0 | 5 | NCI C18186, gene MET |
| MAGEA4; MLL; p53 | 0; 0; 0 | 1; 1; 1 | HGNC MAGEA4, KMT2A, TP53 |
| Folate Receptor Alpha | 0 | 1 | NCI, gene FOLR1 |
| BRCA | 14 | 14, naming BRCA1 and BRCA2 | NCI C192893 |
| TMB-H; BRCA1/2; Zzz9; High | 0 | 0, `partial`, FDA's markers listed | NCI C156025 has no "TMB"; in no source; in no source; 8 concepts |
| TBXT; PPIB | 0, offers "T"; "B" | 0, `partial`, no offer | NCI doesn't give the protein that name |

Also: NCI off and HGNC off each give `partial`. Repeat the sweep with the finished program: none fewer than today. `make compatibility-check` and `make ratchets` pass, and the register loses its line.

## Where this stands

- **Changes:** the search reads the marker's names from HGNC and the NCI Thesaurus and includes the rows under them. **Goes:** the three typed spellings, their register line, and the offers. **Proof:** the table above as cases from recorded replies, and the sweep over 1,563 names.
- Not compiled yet: no build place was free on January 2. The cases' HGNC and NCI replies can only be recorded with the new program.
- **A gene is read from NCI's label instead of its number.** NCI calls a gene "EGFR Gene", with HGNC's symbol. In the whole Thesaurus that holds for 6,520 of the 6,550 genes that state HGNC's number, and no label has another gene's symbol. So the first reply settles the gene, without a request for its number.
- **The name of a gene's protein comes from NCI's exact-name search for the symbol,** one request, and only when FDA prints another of HGNC's names: today for ERBB2 and CD274. `genes_named` isn't used: it also finds names that only the gene's record has, such as T for TBXT.
- Run over the files, this rule gives the prepared result for each of the 1,563 names. Requests to NCI: none for 232 names, one for 1,097, two for 210, more for 24 names of a concept that FDA prints several ways, such as circulating tumor DNA.
- Groups stay: without them 14 names lose their rows, and BRCA, which finds 14 today, finds 0. They need no request.
- A second concept with the name still takes a request. Without that check 112 names find other rows, such as "Andorra" the 25 cells with "and".
- Ruling 1430 stands in no file of `sdlc/decisions/`, so no ruling is replaced there.
