# BioMCP development

Read `README.md` for current behavior and `sdlc/plan.md` for the release plan.

Keep credentials out of Git. Respect source redistribution terms. Run about three build-machine jobs per ticket, never a build or test on the coordination host: the targeted test red, then green with every focused target (including `make docs-check` for documentation and release metadata changes) in one combined job, then the full check once on the final tip; run more only for a question you name. Submit them with the job command your brief gives you. Landing runs `make landing-gate`; never run it yourself.

`crates/biomcp-adapters/src/drug_table/` says which drug a name means, from a table whose rules all live in `scripts/drug_table.py` and the three scripts its first lines name. No command asks it yet; each one that moves to it loses its own way of deciding.
Refresh it with `python3 scripts/drug_table.py build FOLDER --download`, never by hand; a release refuses sources older than two months.

A gene name counts only when HGNC, UniProt or the NCI Thesaurus lists it; `crates/biomcp-query/src/gene/name_rule.rs` decides it. Add no name or spelling rule by hand.

FDA's lists of biologics join by licence number, never by a list of names: `crates/biomcp-adapters/src/purple_book/licence.rs`.

Keep no list of words by hand that a source keeps for us: join two sources by their identifiers. Where no join exists, the list has one line in `crates/biomcp/tests/ratchets/word_lists.txt` with its source, the day it was read, how its age is noticed, and what a reply says about a word that isn't in it. `make ratchets` fails without that line.

Before a ticket states a rule, run the rule over the source's whole file and read what it adds and what it loses. Say the counts in the ticket. A rule tried only on examples is wrong elsewhere.

A reply never says `complete` when an option didn't understand the spelling it was given. It refuses, or says so and is `partial`.
