# BioMCP development

Read `README.md` for current behavior and `sdlc/plan.md` for the release plan.

Keep credentials out of Git. Respect source redistribution terms. Run about three build-machine jobs per ticket, never a build or test on the coordination host: the targeted test red, then green with every focused target (including `make docs-check` for documentation and release metadata changes) in one combined job, then the full check once on the final tip; run more only for a question you name. Submit them with the job command your brief gives you. Landing runs `make landing-gate`; never run it yourself.

Every entity (drug, gene, variant, disease, marker, trial, test) and every name of one comes from its original source: a data file downloaded from the publisher, or the publisher's API. Write no list of words, names or spellings by hand, and build no table of our own that merges sources. Join sources by their own identifiers when a question is asked. Where no source answers, the reply says so; it doesn't guess. Before you replace a list, ask whether the feature that needs it is worth keeping.

The only exception is a list that is load-bearing and approved by the project owner. Its line in `crates/biomcp/tests/ratchets/word_lists.txt` says what breaks without it and why no source can do it. Three are approved: the words placebo and sham, the six spellings of an exon deletion or insertion, and the record of cBioPortal studies that commercial use may and may not see. The lists under `leaving` go. Add none and lengthen none: the check refuses it.

Two joins to follow: `crates/biomcp-query/src/gene/name_rule.rs` decides a gene's name from HGNC, UniProt and the NCI Thesaurus; `crates/biomcp-adapters/src/purple_book/licence.rs` joins FDA's lists of biologics by licence number.

Before a ticket states a rule, run the rule over the source's whole file and read what it adds and what it loses. Say the counts in the ticket. A rule tried only on examples is wrong elsewhere.

A reply never says `complete` when an option didn't understand the spelling it was given. It refuses, or says so and is `partial`.
