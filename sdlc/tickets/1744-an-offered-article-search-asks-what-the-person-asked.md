# 1744 — An offered article search asks what the person asked

Status: OPEN.

Milestone: 1.1
Reader: yes, because an offered search that asks something else finds nothing or the wrong papers.

Worth: B, wrong since before 1.0.4.
Files: the offers of an article search in `crates/biomcp-query/src/article/`, cases

## Outcome

- An offered article search never rewrites PubMed's own syntax (a field tag, a range) into another question.
- Every option that a refusal names exists.

Not in this ticket, and the same as on main: the offer asks for every typed word also where PubMed read a typed `or` or `not` as an operator, and nothing in the reply says so yet. `the heart attack or myocardial infarction` finds 335,022 papers and its offer 2,540. Saying so is next in the plan, as a piece of its own.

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

- What changes: the offered title and abstract search leaves a query with PubMed's own syntax alone, and a refusal names only options that the command takes.
- What gets deleted: the code that read a tag and rewrote the words around it.
- What will prove it: every field of PubMed's own list, real article titles with their own papers, every article search of the cases, and the three rows recorded.

Round 3, January 2, 2027; built and checked, ready for review.

- A query with a field tag, a date range or a square bracket outside quotes isn't rewritten. PubMed's 48 fields by short and full name, and the 16 date fields as ranges, are 112 queries: main rewrote 94, now none.
- `search article stem cell` names only options the command takes. A test asks the same of every request in the cases.
- The offer asks for every typed word, joined as on main. Round 1 joined a lower-case `or` and `not` as PubMed reads them; that was taken back, because the offer is the way to a paper that PubMed's plain reading misses.
- An operator typed in capitals stays an operator, and words side by side after a capital OR or NOT end the offer: PubMed reads them in another order than the offer could write.
- Taken out after the second review: a sentence that said when PubMed read a typed `or` or `not` as an operator. It was worked out from PubMed's expansion of the terms and stayed silent beside a filter, beside a quoted phrase that wasn't found, and when `or` joined two names with the same expansion (10 of 17 such searches).
- Offers that differ from main, measured: of 140 real titles with `or` or `not`, one offer is lost, "Danger from OR fires still a serious problem. ASA Panel reports risks" (PMID 12578111), where the capital OR for operating room is an operator to PubMed. Of 219 plain searches two are lost, both with `2-[18F]`. Of 2,879 random titles 358 hold a square bracket, 345 of them translated titles wholly in brackets, for which main offers nothing either; for 5 of the other 13 main offered a broken term such as `Pillar[6]`.
- Known gap: the stop list (`word_lists.txt`, leaving after 1.1) holds words PubMed searches, as on main.
- Files beyond the ticket's list: `crates/biomcp-types/src/query/article_strict.rs` builds the offer's text, `crates/biomcp/src/grammar/` the option names.
