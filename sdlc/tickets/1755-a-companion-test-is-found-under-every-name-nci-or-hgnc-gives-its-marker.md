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

- What changes: `--biomarker` also finds the rows that print the marker under another name, when HGNC gives the typed text and the printed text to one gene, or NCI's own exact-name search gives both to one concept. The reply says which names were searched. A name that no source gives to one marker finds only its own wording, and with no rows the reply is `partial` and lists what FDA prints.
- What gets deleted: the three hand-typed spellings in `fda_cdx/biomarker.rs` and their line in the register of hand-kept lists.
- What will prove it: the four calls of the ticket, red on main; then every marker FDA prints, under each name HGNC and NCI give it, through the program, with the counts before and after.
