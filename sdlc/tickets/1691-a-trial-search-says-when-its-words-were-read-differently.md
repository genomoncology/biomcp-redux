# 1691 — A trial search says when its words were read differently

Status: OPEN.

Milestone: 1.0.4 for marks that are ignored without a word; gene symbols that are also words come after 1.1

## Outcome

A trial search whose words the registry reads differently than they were written says so at the top, with the number that the exact words would give.

## Why

- `RAS(ON)` gave 1,041 trials, nearly all unrelated, because the registry drops the marks.
- `KIT inhibitor` gave 301, many about a test kit. The reply warns that KIT is missing in many rows; an agent still read them.

## Change

- Marks that the registry ignores, inside a search word: one notice, naming the words that were really searched, and a `next` call with the exact phrase if the registry has one.
- A gene symbol that is also a word: rows in which the symbol doesn't stand as a gene come last, marked. None is dropped, and the total stays the registry's.
- Look first at how the registry's own query language can ask for the exact form.

## Proof

- Both searches above, recorded: red before the change.
- KIT, MET and one symbol that is no word, twenty rows each read by eye: no row about the gene is marked as something else.
- A search without marks and without such a symbol is byte for byte the same.
