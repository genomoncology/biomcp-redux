# 1744 — An offered article search asks what the person asked

Status: OPEN.

Milestone: 1.1
Reader: yes, because an offered search that asks something else finds nothing or the wrong papers.

Worth: B, wrong since before 1.0.4.
Files: the offers of an article search in `crates/biomcp-query/src/article/`, cases

## Outcome

A search that an article reply offers asks what the person asked, and every option it names exists.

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

- What changes: the offered title and abstract search leaves a query with a field tag alone, and a refusal names only options that the command takes.
- What gets deleted: the code that read a tag and rewrote the words around it.
- What will prove it: every field of PubMed's own list, real article titles, every article search of the cases, and the three rows recorded.

Built and checked on main as of January 2, 2027; ready for review.

- Why the rewriting exists: when PubMed leaves words out of a search, the offered call asks for every word in the title or abstract (ticket 0334), so it stays for plain text.
- Field tags and ranges: PubMed's list of 48 fields, by short and full name, is 94 queries; main rewrote 78, now none. The 16 date fields as ranges: all rewritten on main, now none. A square bracket outside quotes ends the offer.
- `or` and `not`: the source is PubMed's own translation of a query (esearch, `querytranslation`), read January 1 and 2, 2027. It reads `or` and `not` as operators in lower and upper case and as plain words in mixed case (`Or`, `Not`), leaves out a lower-case `and`, joins bare words side by side before it reads an operator, and reads tagged terms from the left. The offer now does the same: `known or putative cancer genes` is offered as `known[Title/Abstract] OR (putative[Title/Abstract] AND cancer[Title/Abstract] AND genes[Title/Abstract])`.
- Checked on 200 real titles that hold `or` or `not` (59 from 2,879 random PubMed titles, the rest from PubMed's title search). Each offer and its typed title were translated by PubMed with stand-in words and compared as trees. Main offered for 195, and 183 asked something PubMed doesn't read in the title. Now 182 are offered and none differs: 132 the same; 43 the same once the words the offer leaves out are set aside, in 29 a word of the old stop list that PubMed searches (`after`, `who`, `other`, `against`, `over`, `under`) and in 14 two stop words that PubMed took for an author's name in the stand-in text; 7 with a quoted phrase kept whole. All 190 offers with OR or NOT were sent and answered.
- 13 of the 195 lose the offer, each one that joined with AND what PubMed reads as OR: 7 hold `and/or`, which PubMed reads as OR and no tagged word says; 3 hold bare words in parentheses after an operator, which PubMed read as words in some probes and as a group in others; 3 hold `or not`, `(or` or `or not?`.
- 219 plain searches, nearly all real titles: 173 offers as on main, 30 now with OR or NOT, 13 without an offer before and after, 3 lost (two with `2-[18F]`, one with parentheses after `or`).
- Square brackets: PubMed reads a bracket after a word as a field tag and drops it, so `Pillar[6]arene` is searched as "pillar arene"; main offered `Pillar[6]` as a term. Of 2,879 random titles 358 hold a bracket: 345 are translated titles wholly in brackets, 13 hold one inside. Main offers nothing for the first kind (0 of 150) and a broken term for 5 of the 13. Now none is offered, and the reply says nothing untrue: it lists the words PubMed ignored.
- `search article stem cell` names only options the command takes.
- Known gaps, none new: a translated title typed with its brackets gets no offer, though PubMed says it drops both brackets (134 of 150 such titles had words left out); `or not` and `and/or` get none; the stop list (`word_lists.txt`, leaving after 1.1) holds words PubMed searches, so 29 of 182 offers, and 23 of the 203 for the plain searches, ask for one word fewer than PubMed does.
- An offer with OR is wider than one with AND: for the title `Targeted sequencing of 36 known or putative colorectal cancer susceptibility genes` it finds 260 papers, where PubMed's plain search finds 1,738.
- Assumed: PubMed reads operators tomorrow as it did on these two days; nothing reads that again by itself.
- Files beyond the ticket's list: the offer's text is built in `crates/biomcp-types/src/query/article_strict.rs`, the option names in `crates/biomcp/src/grammar/`, and the new private type has its line in `crates/biomcp/tests/ratchets/content_types/wrappers.txt`.
