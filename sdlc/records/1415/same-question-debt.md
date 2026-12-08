# Same-question sweep: starting debt (1415, 2026-12-08)

The live sweep (`make same-question-sweep`) was run on this branch after merging main at 0fe3f7f80. Without the allow list, 53 of the 364 groups then in the file disagreed. Each is now listed in `tests/same-question-known.json` with the open ticket that fixes it and what the sweep saw. With the list, the run passes, and a listed group that starts to agree fails until its entry is removed.

| Ticket | Groups | What disagrees |
| --- | --- | --- |
| 1409 | 1 | `get drug hydrocortisone` opens the acetate; cortisol and Cortef open hydrocortisone |
| 1411 | 1 | Article search for hydrocortisone is complete with 0 against 4,668 for Cortef |
| 1414 | 4 | Label lookups: Wellbutrin and Glucophage absent; adalimumab against Humira and the valproate names open different labels |
| 1416 | 1 | Exact-condition trial search in lower case is complete with 0 |
| 1417 | 13 | Other ID forms: NCBIGene and ENTREZ gene IDs, UniProt entry names, accession-shaped symbols (P2RY12, P2RY13), legacy variant names (MTHFR C677T, F5 R506Q), a merged rsID, an alternate HPO ID in sections, a ChEMBL ID for pembrolizumab, a study ID in upper case |
| 1420 | 24 | Drug names widen differently: FAERS and trial totals for paracetamol, aspirin, adrenaline, Cortef, Coumadin, Plavix, Advil, Zoloft and T-DXd; CPIC and ClinPGx for Plavix, Coumadin and paracetamol; Enhertu, Entresto and STI571 records; a Klor-Con recall total |
| 1421 | 9 | Gene aliases: ClinVar and variant search for HER2, MLL2, TAZ and p16 complete with 0; HER1, cMYC and MST-1 absent in `get gene` or `get protein` |

Three listings are a judgement worth checking by the owning ticket: the study ID in upper case and the ChEMBL ID for pembrolizumab are not named in 1417's outcome, and `get gene HER1` absent is filed under 1421 although `get gene` already resolves through HGNC.

## Groups taken out

The earlier sweep file mixed questions in some groups. Each group now holds one question and states what must agree. Removed as not one promised question:

- Free-text searches whose spelling the source matches as it likes: trial conditions as text against an ontology ID (NSCLC, ALS, Crohn's; 1418 adds a notice pointing to `--condition-id`), OLS disease text (NSCLC, leukaemia), Cellosaurus text (MOLM-13, MCF 7, NCIt code against a disease name), Reactome text (signalling), MyChem drug text search, and FDA companion diagnostic biomarker wording (PD-L1, PDL1, CD274).
- Ways that ask about something else: `get gene TTF1` (an approved symbol of its own, not NKX2-1), `get disease OMIM:105400` (ALS type 1), Gleevec in Drugs@FDA (two applications), `get drug "vitamin B12"` (a class name), `get protein CDKN2A` (two proteins), `search trial --acronym` against `--id`, searches with and without a species filter, and variant recurrence and ClinVar assertion ways the commands refuse as asked (they need one allele and an explicit cohort).
- Duplicates of other groups.

## A broken alias fails the sweep

With HGNC's alias lookup in `crates/biomcp-query/src/gene/resolve.rs` pointed at previous symbols instead, `make same-question-sweep SWEEP_GROUPS="gene.get.erbb2 trial.gene.erbb2-alias"` failed: HER2 and Her2 became absent while ERBB2 opened HGNC:3430, so `gene.get.erbb2` and `gene.get.erbb2-alias-case` disagreed. The same groups passed on the unchanged code. Trial search by HER2 turned `partial` under the break, which is honest and so not a disagreement.
