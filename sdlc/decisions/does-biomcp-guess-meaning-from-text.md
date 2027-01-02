# Does BioMCP guess meaning from text?

**Answer:** Never. BioMCP builds a request, sends it, reads the reply, fills typed values and prints them. It has no patterns that spot genes, drugs, diseases or variants in free text; no hand-made lists of terms, synonyms or stopwords; no query rewriting or retries with altered queries; no intent detection or keyword routing; no score blends or rerankers; and no special cases for particular inputs. An ambiguous name comes back as candidates.

These are allowed, because they are mechanical or come from a source:

- Parsing an input the caller marked with an option or prefix, by a published standard such as HGVS.
- A source's own names and matching rules, returned as candidates when they tie.
- Fixed request construction that the reply echoes, such as the order of terms in a PubMed query.
- Removing duplicates by identifier, and stated layout rules such as taking turns by source rank.
- A sort the caller asks for.

Some searches run more than the typed words. The reply names every such retry.

| Search | What else it tries | Whose ruling |
|---|---|---|
| Drug name | The other names drug sources give that exact name | Ian, November 6, 2026 |
| Gene name | HGNC's symbols, previous symbols and aliases, then UniProt's synonyms, then HGNC's names without hyphens and spaces, its approved names last, then the NCI Thesaurus, which opens a gene only by a name that is one letter in front of its symbol or of an alias that is its alone, else offers it | PM, December 8 and 31 |
| Gene name with a hyphen or a point that HGNC gives to one gene, while its letters are another gene's in HGNC | UniProt's and the NCI Thesaurus's exact names. For another gene's symbol they open one candidate when they agree, else every candidate is offered. For another gene's alias HGNC's gene stays, unless both name the other gene. A change that only one of the genes has decides | PM, December 31 |
| Protein change in trials | Its other spellings, unless `--exact-term` | PM, November 12 |
| Trial sponsor or facility | The registry's broader search, after zero matches | PM, October 30 |

**What holds this:** `crates/biomcp/tests/ratchets/word_lists.rs`, a check that every landing runs. It finds lists of words and shipped copies of a source and fails on a new one. `word_lists.txt` beside it has four parts: lists approved by name, a publisher's whole files that a script remakes, a publisher's own words, and the lists that are leaving, whose number and entries only fall. An approved list doesn't grow either, except the record of cBioPortal studies read, through its script. Ian decided on January 2, 2027 that every entity and its names come from the original source, a downloaded data file or an API, and that no hand-kept list and no merged table of ours stays. A list without which something breaks, and which no source can replace, needs Ian's approval by name. The check can't tell a publisher's own words from a typed list, so the reviewer compares each new line of that part with the publisher's page. It also doesn't see a raised number, a longer list in another part, a rule that holds no list, a list of fewer than four words, or a new list in the `biomcp` crate; a reviewer looks for those.

**Why:** Ian, October 24, 2026, after an audit found about 45 text hacks in BioMCP 0.9. Sources can state what 0.9 guessed.
