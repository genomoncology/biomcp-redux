# 1684 — New drugs are found by every name in the NCI Thesaurus

Status: COMPLETE.
Landed: b0874ddc30dbd5157fbbfe09e5f0659542b2d2cd

Milestone: 1.1

Cut on December 30, 2026 to its first rule, after a second outside review. **Trial searches stay as they were:** a code name such as IMM-01 also stands for other things, and no list of exceptions can be proved complete (5,902 codes had been searched, and the review still found three that brought wrong trials). Those codes come back as a ticket of their own, with a rule that the trials themselves prove.

## Outcome

A person who asks which drugs act on a target gets the drugs that the NCI Thesaurus ties to it, and finds a new drug there by any of its names, code names included.

## Why

New drugs are in the NCI Thesaurus before other sources have them. Zoldonrasib isn't in ChEMBL; the Thesaurus has it as C201828 with the names RMC-9805, RM-036 and others, and a definition: an "orally bioavailable covalent tri-complex inhibitor of the oncogenic KRAS substitution mutation G12D". Of eight new drugs tried on December 28, 2026, all eight were there, and three had a definition.

For the question "which drugs act on this target" it is also the missing source: in a measured run BioMCP named 96 of 108 KRAS drugs, but only 54 with a source that says so. Own scripts had 71. (Counted with the key corrected on December 28, 2026.)

Of the 54 it left without a source, NCI's target field names KRAS for 27. For most of the 54, no reply of that run held words that tie the drug to KRAS. So this ticket comes first in 1.1.

## The source

- `https://api-evsrest.nci.nih.gov/api/v1`, keyless. The search is `/concept/ncit/search?term=…&include=synonyms,definitions`.
- Terms: "The NCI Thesaurus™ is released under the Creative Commons Attribution 4.0 International license (CC BY 4.0)" (<https://evs.nci.nih.gov/ftp1/NCI_Thesaurus/ThesaurusTermsofUse.htm>). So it is an attribution source.
- The page doesn't speak of names and definitions that other contributors gave. Each carries its `source`: use NCI's own, and look at each other contributor before using theirs.
- No stated rate limit was found. Ask one at a time, and keep replies.
- The version is in the reply's metadata; 26.12b was the latest on December 28, 2026.

## Change

An outside reading of the first design, with NCI's files and interface, made it smaller (December 28, 2026).

- **From a target to its drugs:** `drug search` with `target: KRAS` answers, where it is refused today. One search with inverse associations gave the target links of KRAS (60 KB), one list request all 83 records with names, parents and targets (151 KB). Each drug comes with its names, its concept link, the version, and how it is tied to the target:
  - the target field (`Has_Target`), with the mutation if NCI names one,
  - the class, such as `KRAS G12D Inhibitor`, shown apart: BI 1701963 stands in the class Pan-KRAS and acts on SOS1.
  - A word in a definition is no evidence and isn't used: zotatifin's definition names KRAS, and it binds eIF4A.
- **Asked live, with a saved copy** by version, like other live sources. Packing it (46 MB zipped, 756 MB open) comes only if the live way proves too slow or too often down: on the same day five searches in a row answered 504. Measure over three days first.
- **The list of a target's drugs is short enough to arrive whole:** at most 18,000 characters a page, for the reason in 1687.
- **When NCI doesn't answer,** the reply is `partial` and says so. Never a shorter list without a word.
- **What it can't do is said in the reply:** many drugs are known only from their trials. The next call is the trial search for the target.

**Changed after an outside review, December 30, 2026.** The review ran 40 drugs and 16 targets and found wrong trials, missing drugs and cut replies that passed as complete. So:

- **A target is one thing under all its names.** HGNC gives the gene, NCI's code gives its protein, and the classes are those that the target's drugs stand in.
- **Nothing cut passes as complete.** At every request what came back is compared with what was asked for and with NCI's total.
- **The way to ChEMBL stays.** Before, `--target` was refused with a pointer to `get protein ID chembl`. A target's reply now names that call as its second next call, for a gene and for a protein's accession.

## Not in this ticket

Diseases and biomarkers. The rest of the hierarchy. Definitions as cards. A general search of the Thesaurus. Joining this into every drug search.

## Proof

- KRAS, KIT and MET against lists checked by hand: how many found, how many wrong, and which way each was found.
- A target whose name is also a word (`KIT`, `MET`) brings no drug that only has the word.
- Recorded replies for zoldonrasib, daraxonrasib, cemdisiran (one active and one retired concept), setidegrasib (two concepts, ASP3082 apart), and a name that isn't there.
- Every trial search answers byte for byte as before.
- A search that finds nothing says that the Thesaurus was asked.
- The peak memory and the time of `drug get`, before and after.

## Where this stands

- **What changes.** Keeps `search drug --target` (source `ncit`, with the shared `sized_page.rs` page cutting also used by `trial/drugs.rs` and the next calls to trials and ChEMBL) and `search drug NAME --source ncit`. Restores trial searches, article searches and drug name expansion to `origin/main` behavior.
- **What gets deleted.** The trial code-name expansion rule in full: `trial/code_names.rs`, `trial/ncit_names.rs`, `ctgov/other_names.rs`, second-rule changes in `trial/drug_names.rs`, `drug/name_fit.rs`, `drug/name_gather.rs`, `drug/search_names.rs`, `biomcp-types/src/text_match.rs`, unused `ncit` adapter helpers (`DrugNames`, `drug_names`, `code_names`, `has_other_names`), their ratchet/doc/release-note/feature entries, second-rule test adjustments, and `tests/cases/trial/ncit-names*.yaml` with their recordings.
- **What will prove it.** `git diff origin/main...HEAD` shows no trial behavior change outside `sized_page.rs`, no recorded reply outside `drug/ncit*` differs from main, all `drug/ncit*.yaml` and required case groups (`trial`, `article`, `drug`, `gene`, `search`, `mcp`, `help`, `next`, `schema`, `fields`, `sections`, `section-fields`) pass, and the full format/reference/first-read/schema/lint/ratchets/compatibility/secrets/public-scan checks pass.

**The live look, December 29, 2026, version 26.11e, one request at a time.** NCI's whole list of target links (6,998 links from its drugs to 1,097 targets, seven requests, 35 s) was the yardstick.

| Target | Drugs in NCI's own list | First 100 rows of a `contains` search | A `phrase` search read whole | Rows, size, time of the phrase search | List request |
| --- | --- | --- | --- | --- | --- |
| KRAS | 83 | 83 | 83 | 217, 355 KB, 1.6 s | 92 records, 189 KB, 1.3 s |
| KIT | 46 | 46 | 46 | 175, 290 KB, 0.9 s | 67 records, 195 KB, 2.7 s |
| MET | 78 | 78 | 78 | 214, 351 KB, 2.2 s | 95 records, 234 KB, 1.8 s |
| CLDN18 | 50 | 50 | 0 | 4, 6 KB, 1.7 s | |
| EGFR | 219 | **205** | 219 | 554, 987 KB, 2.5 s | |
| HER2 | 169 | **164** | 169 | 373, 648 KB, 2.2 s | |

PD-1 (110), ALK (31), AR (54), TNF (5), CD20 (75) and RAS (10): the phrase search has all of them; the `contains` search lacks one for AR.

- **The way holds, changed in one point.** The search has to be a phrase search read whole, whose `total` proves that nothing was cut. A first page of 100 rows lost 14 drugs for EGFR, among its targets T790M, and 5 for HER2, without a word. `contains` can't be read whole: MET matches 17,606 concepts, because "met" stands inside other words.
- **CLDN18** is the exception: NCI's target is `CLDN18.2`, one word to a phrase search. NCI's own link from the gene to its proteins leads there.
- **Which concepts are the target:** those with the typed name among NCI's own names, in its letter case if one has it that way (Methionine is `Met`, not `MET`), and its variants and isoforms. `ALK-5`, `PD-1 Ligand 2` and `TNF-R1` are other targets. For a gene whose protein doesn't carry its symbol (TLR9, Toll-Like Receptor 9), NCI's own link from gene to product gives the target: 54 genes with 127 of the 6,998 links are found only that way. NCI ties no drug to KLKB1 or GLP1R.
- **Names.** RMC-9805, PTG-300, MK-1084 and ALN-CC5 are there as code names. Icotrokinra and setidegrasib have no other name at NCI. The registry's own trials state JNJ-77242113 (four trials) and ASP3082 (four). Sintilimab stands in one trial of fulzerasib, so it isn't taken.
- **Spelling counts.** ClinicalTrials.gov finds the same trials by `MK-1084` and `MK1084` (18), and none by `MK 1084`. NCI has all three, so a spelling without a space is taken.
- **Combination brands.** Lonsurf, Hyzaar, Kaletra, Opdualag, Phesgo, Inqovi and Biktarvy each lead to the concept of the whole combination, never to one ingredient. Trikafta isn't there.

**Measured again after the review, December 30, 2026,** a debug build, one search at a time.

Targets, each read whole, against NCI's own list of links:

| Target | Drugs listed | By target field, of NCI's own list | By class only | Seconds |
| --- | --- | --- | --- | --- |
| KRAS | 92 | 83 of 83 | 9 | 14.6, with the first read of HGNC |
| KIT | 69 | 46 of 46 | 23 | 7.5 |
| MET | 95 | 78 of 78 | 17 | 5.3 |
| CLDN18 | 57 | 50 of 50 | 7 | 7.4 |
| HER2, ERBB2, HER-2 | 195 | 169 of 169 | 26 | 7.5 |
| EGFR | 258 | 219 of 219 | 39 | 9.0 |
| TROP2, TROP-2, TACSTD2 | 25 | 22 of 22 | 3 | 8.6 |
| PD-1, PDCD1 | 122 | 110 of 110 | 12 | 7.8 |

- ALK (31), TNF (5), RAS (10) and TLR9 (19) are whole too. AR has 53 of 54 and CD20 74 of 75: the missing two are classes of drugs, which the reply names as not opened.
- PD-1 Ligand 2 stays apart (3 drugs). `AKT` is NCI's own target, and the reply says that it isn't AKT1 alone. NCI ties no drug to GLP1R.
- One row was found wrong by eye: clospirazine hydrochloride, an antipsychotic that NCI put in its class KRAS G12C Inhibitor. Its row names only that class.
- Over 880 genes, compared without the network, the classes that the target's drugs stand in give 1,221 of 1,233 class rows.

**Status after cutting the second rule, December 30, 2026.**

- **Done.** Removed the trial code-name expansion code, helpers, ratchet entries, release-note/feature/doc text, and `trial/ncit-names*` cases and recordings; restored `ctgov/mod.rs`, `trial.rs`, `trial/drug_names.rs`, `drug/name_fit.rs`, `drug/name_gather.rs`, `drug/search_names.rs`, `biomcp-types/src/text_match.rs`, `brand_parity.rs`, `trial_binding.rs`, and `tests/cases/search/drug-names/budget-label.yaml` to `origin/main`. Under `trial/`, only `crates/biomcp-query/src/trial/drugs.rs` (shared `sized_page.rs`) and `crates/biomcp-types/src/query/trial.rs` (`TrialSearch::drugs_against`) differ from `origin/main`; no recorded reply outside `tests/replies/drug/ncit-*` differs.
- **Verified.** Passed `dropped-fields/ncit`, `make fmt`, `make reference-check`, `grammar::reference_contract::`, `make first-read-check`, `make schema-check`, `make compatibility-check`, `RUST_TEST_THREADS=2 make ratchets`, `make lint-workspace`, all 1,652 cases across `trial`, `article`, `drug`, `gene`, `search`, `mcp`, `help`, `next`, `schema`, `fields`, `sections`, `section-fields`, and `local` (1,650 passed in the 6-thread batch; 2 wall-clock/load timeouts passed in 6.86 s when rerun at 2 threads), `release/secrets.py history` since merge base, and `public-scan --diff origin/main` (0 findings).

**Not proved.**

- Whether NCI's own target fields and classes are right.
- `make site-build`, `make full-suite`, `make library-tests` outside the tested targets, `schema-discovery/help-examples`, and `scripts/reply_diff.py` transcript diff against `origin/main`.
- Peak memory and time of `get drug` before and after (not re-measured after cutting the second rule; `get drug` code paths are unchanged from `origin/main`).
