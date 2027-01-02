# 1744 — An offered article search asks what the person asked

Status: OPEN.

Milestone: 1.1
Reader: yes, because an offered search that asks something else finds nothing or the wrong papers.

Worth: B, wrong since before 1.0.4.
Files: the offers of an article search in `crates/biomcp-query/src/article/`, cases

## Outcome

- An offered article search never rewrites PubMed's own syntax (a field tag, a range) into another question.
- Every option that a refusal names exists.
- For a search that is typed words alone, the reply says when PubMed read a lower-case `or` or `not` between them as an operator and the offered search asks for all the words instead.

Cut on January 2, 2027, after the second review. Not in this ticket, the same on main before and after it, and next in the plan as one piece of its own: the offer still asks for every typed word, and nothing says so, when

- a gene, date, author or other filter stands beside the typed `or` or `not` (`search article --gene BRAF "melanoma or glioma in the elderly"`: 40,007 papers, the offer 0);
- a quoted phrase in the search wasn't found (`"osimertinib brain uptake" or lorlatinib`: 963, the offer 0);
- a lower-case `or` stands beside a capital OR (`asthma or COPD with (statin OR fibrate)`: 810, the offer 14).

## Problem

Read on December 31, 2026:

- `"HRS 7058" AND ("2015/01/01"[dp] : "2026/12/31"[dp])` finds 8 papers at PubMed. The offered search turns the range's ":" into "AND" and finds 0.
- `Smith J[au]` is offered as `Smith[Title/Abstract] AND J[au]`.
- `search article stem cell`, without quotes, names the option `--retracted <include|exclude>`, which the command line refuses.

## Change

- A query with PubMed's own syntax in it (a field tag, a range) isn't rewritten: it is offered as it stands or not at all.
- Options named in a refusal come from the command's own list of options.

## Proof

- A whole source: every field tag that PubMed's own list of search fields holds, once in a query. None is rewritten into another.
- The three rows, recorded: red before. Every offered call of the article cases is sent once more and answers.
- 40 plain searches keep their offers.

## Where this stands

- What changes: the offered title and abstract search leaves a query with PubMed's own syntax alone, a refusal names only options that the command takes, and the reply says when PubMed read an operator between the typed words.
- What gets deleted: the code that read a tag and rewrote the words around it.
- What will prove it: every field of PubMed's own list, real article titles with their own papers, every article search of the cases, and the reader's rows recorded.

Round 2, January 2, 2027; built, checked and read. The second reader found every offer that this ticket promises sound and the three cases above unmet; the Outcome was cut to what is proved, with no change to the program.

- Taken back: round 1 joined a lower-case `or` and `not` in the offer as PubMed reads them. That was wrong, because the offer is the other reading: the way to a paper that PubMed's plain reading misses. Of the reader's 70 real titles with `not`, main's offer found the title's own paper for 54 and round 1's for 11. The offer again asks for every typed word, joined as main joins them.
- Kept from round 1: a query with a field tag, a date range or a square bracket outside quotes isn't rewritten. PubMed's 48 fields by short and full name, and the 16 date fields as ranges, are 112 queries: main rewrote 94, now none. `search article stem cell` names only options the command takes. An operator typed in capitals stays an operator, and words side by side after a capital OR or NOT end the offer.
- Added: PubMed's reply carries its own translation of the query and, for each typed term, that term's expansion (`querytranslation`, `translationset`). An OR whose sides don't all come from one term's expansion, and any NOT, is one PubMed read between the typed words. When the offered search holds no such operator, one sentence beside it says so, for example: "PubMed read NOT between the words of this search and left out papers with the words after it; the offered PubMed search asks for those words too." It is said only for a search that is the typed words alone, without a gene, a drug's other names or a filter.
- The rule over 1,125 real typed texts at PubMed: of 710 with no operator typed, none gets the sentence; of 403 with a lower-case `or` or `not`, 381 do. In the other 22 PubMed says it ignored the word, searched it as a word, or gave back the typed text as its translation.
- The title's own paper, asked of PubMed for each offer. The reader's 70 titles with `not`: main 54, now 54. The reader's 70 with `or`: main 50, now 49; the one lost is "Danger from OR fires still a serious problem. ASA Panel reports risks" (PMID 12578111), where the capital OR for operating room is an operator to PubMed and ends the offer. My 200 titles with `or` or `not`: main 149 of 195 offers, now the same 195 offers and 149. PMIDs 12590707, 20190899, 21565031 and 10184118 are found again, and the two searches with `&` after `or` are offered with AND only.
- 219 plain searches against main: 204 the same offer, 13 none before or after, 2 lost, both with `2-[18F]`.
- The sentence stands beside 183 of those 195 offers, 118 of the reader's 133, and 30 of 31 plain searches with `or` or `not`.
- Square brackets, measured in round 1: of 2,879 random titles 358 hold one, 345 of them translated titles wholly in brackets, for which main offers nothing either; main offered a broken term such as `Pillar[6]` for 5 of 13 others.
- Known gaps: the three cut from the Outcome, and no sentence when PubMed gives back the typed text as its translation. The stop list (`word_lists.txt`, leaving after 1.1) holds words PubMed searches, as on main.
- Assumed: PubMed's translation keeps its form; the adapter's unit test holds five of its replies of January 2, 2027, and nothing reads that again by itself.
- Files beyond the ticket's list: `crates/biomcp-types/src/query/article_strict.rs` builds the offer's text, `crates/biomcp/src/grammar/` the option names, `crates/biomcp-adapters/src/pubmed/` reads the translation, `crates/biomcp-query/src/article/` says the sentence; two fields have lines in `wrappers.txt`, and two paths left `dropped_fields/pubmed.txt`.
