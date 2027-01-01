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

Built and checked; paused before review, on January 1, 2027.

- Why the rewriting exists: when PubMed leaves words out of a search, the offered call asks for every word in the title or abstract (ticket 0334), so it stays for plain text.
- Brackets outside quotes now end the offer. So do words side by side after OR or NOT, which PubMed groups differently once they are tagged. `"two words"[tiab:~2]` counts as a field tag, so Europe PMC isn't offered for it.
- PubMed's list of 48 fields, by short and full name: 94 queries, 78 rewritten before, none now. The other 16 are date fields that PubMed refuses with a word; as ranges all 16 were rewritten before, none now.
- 219 plain searches, nearly all real titles: 217 keep their offers. Two titles with `2-[18F]` lose theirs; one of those offers found the paper.
- 97 article searches of the cases: only the two rows of this ticket change. All 245 offered calls sent answered; two were partial, both the EGFR deletion at PubMed and LitVar.
- Not solved: PubMed reads a lower-case `or` as OR, and the offer still drops it and joins with AND. Reading it as OR cost 30 of 219 titles their offer, so it was taken back.
- Not run: the whole suite, and a merge with main as it stands now.
