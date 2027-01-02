# 1755 — A companion test is found under every name NCI or HGNC gives its marker

Status: OPEN.

Milestone: 1.1
Reader: yes, because a companion-test search that answers 0 and `complete` tells a doctor no test is approved for a marker that FDA lists.

Worth: A, wrong in 1.0.4.
Files: `crates/biomcp-adapters/src/fda_cdx/biomarker.rs`, the NCI Thesaurus adapter, cases

## Outcome

`search diagnostic --source fda-cdx --biomarker` finds a marker under every name that the NCI Thesaurus or HGNC gives it, and never answers 0 with `complete` while FDA prints the marker another way.

## Problem

Read on December 31, 2026 in 1.0.4 and on main: `--biomarker` with `BRCA1/2`, `MSI High`, `Claudin 18.2` and `HER-2` answers 0, `complete`; `BRCA` gives 14. Three spellings are typed by hand in `biomarker.rs` (MSI-H, CLDN18.2, BRCA); the next one FDA prints is missed in silence.

## Change

- The hand-typed spellings go. A typed marker and FDA's printed marker are the same when the NCI Thesaurus lists both as names of one concept, or HGNC lists both as names of one gene. Tried on January 1, 2027: all three hand-typed pairs, "Claudin 18.2" and "HER-2" come out of NCI.
- A name that NCI gives to many things is no name of one marker: NCI lists the bare word "High" for MSI-H. A synonym counts only when it names one concept among the markers.
- `BRCA1/2` names two genes: the reply is for both and says so.
- A marker that neither source knows: the reply says the wording wasn't matched and offers the markers FDA's list prints; never `complete`.
- When NCI can't be read the reply is `partial` and says so.

## Proof

- Red first: the four calls above.
- The whole source: every marker in FDA's companion list finds its own rows under FDA's spelling, under each NCI name and each HGNC alias of it; counts before and after, none fewer than today. Every NCI synonym that would join two different markers is listed and doesn't join.
- No reply loses a field; `make compatibility-check` passes. The register of hand-kept lists loses this entry.

## Where this stands

Stopped on 2027-01-02 to free the build place; not finished.

**Built.** `--biomarker` also finds the rows that print the marker under another name. The hand list of three spellings is gone, with its line in `word_lists.txt`. The rule, each part from a source:

- HGNC resolves the typed text to one gene. Rows that print the gene's symbol are included. Rows that print a previous symbol or alias are included only when HGNC resolves that spelling to the same gene and every concept NCI's exact-name search gives the spelling is tied to the gene; otherwise the spelling is offered as a next call.
- When the table prints none of the gene's HGNC names, or HGNC names no one gene, NCI's exact-name search is asked. One concept: rows that print a name NCI gives to that concept alone are included, and so are the names of the gene NCI ties it to (its own record, a record under the gene such as an allele, its one encoding gene, or the members of a gene group).
- A name no source gives to one marker finds its own wording. With no rows the reply is `partial` and lists what FDA prints. A failed HGNC or NCI read makes the reply `partial`.

**Proved, live table of 246 rows, before the last three edits:** `HER-2` 0 to 37, `MSI High` 0 to 6, `Claudin 18.2` 0 to 1, `CD274` 0 to 15, `HER2` 35 to 37; `BRCA` 14, `MSI-H` 6, `CLDN18.2` 1, `PD-L1` 15 unchanged. First sweep of 1,718 names (every HGNC and NCI name of every printed marker, every printed line and word): none found fewer rows than its own wording, 288 found more, 1,032 offered a spelling unsearched. The rule was then changed to cut those offers; the sweep has not been run again. Crate tests passed; 391 of 392 focused cases passed.

**Not proved.** The last edits (two Clippy fixes, four lines in `wrappers.txt`, one case line) have not been compiled. `fda-cdx-biomarker-spelling.yaml` fails at step 5 and its later steps have never run: offline, after HGNC was read, the reply names NCI as unread in its notice but lists no `ncit` row under `sources`. Find out why before trusting it. Clippy, ratchets, `compatibility-check` and the public scan of the diff have not passed on this commit.

**Where the ticket and the sources disagree.** `BRCA1/2` is in neither HGNC nor NCI, so it is `partial` with FDA's list, not "both genes". `CLDN18.2` and `BRCA` are joined through NCI's gene links, not through one shared concept. HGNC aliases alone would join five genes to the printed words NOT, B, MSS, HRD and T, hence the NCI guard.

**Known gaps.** `TMB-H` is 0 and `complete`. `HER1` and `dMMR` find only their own wording because NCI gives each name to several concepts. NCI word joins such as "Antibody" to "antibodies" count rows.

**Also touched:** `diagnostic/companion.rs`, `gene/mod.rs`, `gene/resolve.rs`, `fda_cdx/search.rs`, `ncit/raw.rs`, `ncit/marker.rs` (new), tests, generated schemas and reference.

**Next.** Build; fix step 5; run the focused cases, ratchets, Clippy; run the sweep again (`evidence/1-1/1755/sweep.py`) and read every reply that finds more or offers.
