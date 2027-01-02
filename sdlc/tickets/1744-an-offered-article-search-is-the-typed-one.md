# 1744 — An offered article search is the typed one, and a refusal names only options that exist

Status: OPEN.

Milestone: 1.1
Reader: yes, because an offered search that asks something else finds nothing or the wrong papers.

Worth: B, wrong since before 1.0.4.
Files: the offers of an article search in `crates/biomcp-query/src/article/`, the refusals in `crates/biomcp/src/grammar/`, cases

## Outcome

- When PubMed leaves out some of the typed words, doesn't find them or finds nothing, BioMCP offers the same search at Europe PMC, with the typed words letter for letter and every filter.
- No offered article search rewrites the typed text or takes a word out of it. As before, an offer may leave out the whole text or one whole option, such as `--disease`, or name one of several genes or variants that a `--gene` or `--variant` value may mean.
- Words that hold a PubMed field tag get no offer at Europe PMC, which reads the tag as a word. A word in square brackets behind another word counts as a tag, also where it is none, as in `melanoma [corrected]`, so such a title gets no offer. A tag that starts with a digit, `[1au]`, isn't seen, so those words do get one.
- Every option that a refusal names exists in the command it speaks of. Messages for retired commands aren't checked here.

Not in this ticket: what a search itself sends. For a name such as SERENA-4 that PubMed doesn't know, BioMCP also asks for SERENA4, and at Europe PMC it puts the name in quotes. The reply shows both.

## Problem

Read on December 31, 2026, and January 2, 2027:

- BioMCP offered its own version of the typed search, with `[Title/Abstract]` behind each word and a hand-kept list of words to leave out. `"HRS 7058" AND ("2015/01/01"[dp] : "2026/12/31"[dp])` finds 8 papers at PubMed, and the offer turned the range's ":" into "AND" and found 0. `Smith J[au]` was offered as `Smith[Title/Abstract] AND J[au]`, and a tag inside quotes was rewritten too.
- `search article stem cell`, without quotes, names the option `--retracted <include|exclude>`, which the command line refuses. `get phenotype HP:0001083 genes --source ols` names `--section`, and a wrong `--snapshot` names `--pool`; `get phenotype` has neither.

## Change

- The rewriting goes, with its list of words ([does BioMCP guess meaning from text?](../decisions/does-biomcp-guess-meaning-from-text.md)). In its place comes the offer that an empty PubMed search already made.
- A refusal names an argument as the command line takes it, and no message names an option that its command may lack.

## Proof

- Real titles, plain and everyday searches against main: no count changes, and each offer is the typed text.
- The faults as cases, red on main.
- Every option in every refusal is looked up in its command, over all commands.

## Where this stands

Built and checked on January 2, 2027; ready for review.

- Deleted: the `[Title/Abstract]` offer, its list of 80 words left out (`word_lists.txt` has one line less) and its tests. What is left of `article_strict.rs` is `article_words.rs`: whether the text could be a drug name, for the drug lookup, and whether it holds a field tag, for this offer.
- 140 real titles with `or` or `not`: plain PubMed misses 48. The new offer finds 47 of them among its first 25 rows, main's offer 37. The one left, "Hereditary risk of breast cancer: not only BRCA" (PMID 12585649), has no offer, because PubMed says nothing about its words.
- 140 titles, 79 plain and 105 everyday searches against main: no count, term or status differs, and all 294 offers are the typed call plus `--source europepmc`. 14 plain searches with a field tag lose main's offer. For 7 searches made only of words such as `the`, `or` and `zzzzq`, Europe PMC finds nothing either.
- Deleted too: the offer that took a name such as SERENA-4 out of the search. Of 221 real drug codes from the registry, each with the other drug of its trial, 60 were unknown to PubMed. Europe PMC finds papers for 52 of these pairs as typed, and for the other 8 codes when asked alone. The offer without the code found a median of 13,628 papers, and none of its first ten rows ever named the code.
- The test over all commands found more than the readers did: `--section` also in `get disease` and `get pgx`, `--pool` or `--snapshot` in most commands that page, `--limit` in `article text` and `--sort` in `search gwas`. Four messages were published in `biomcp.error/5`, so they stay in the schema and four new ones replace them.
- Known gap: PubMed's first-author tag `[1au]` starts with a digit, like a tracer's `[18F]`, and isn't seen as a tag.
- Known gap: `[corrected]` in a title is taken for a tag. PubMed's reply doesn't settle it. It leaves an unknown field out without a word, and the empty error list that comes with it also comes with the real field `[pmc]`.
- Known gap: messages for retired commands are written apart, and the test doesn't read them.
