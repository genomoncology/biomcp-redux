# 1707 — Ketamine does not get esketamine's safety signals

Status: OPEN.

Milestone: 1.0.4

## Outcome

A search of FDA's safety signals and of its other small lists finds the asked drug and no other drug whose name contains it.

## Why

With 1.0.3 `search drug ketamine --source fda-safety-signals` answers `complete` with two reports, and both are about Spravato, which is esketamine. FDA names esketamine in both. Another drug's safety report is a wrong answer.

`filgrastim` has the same fault: five signals, four about pegfilgrastim and one about tbo-filgrastim.

## Cause

`matches` in crates/biomcp-query/src/drug/fda_list.rs looks for the text anywhere in a cell. Two lists share it.

## Change

- A name matches as a whole word or as several whole words in a row, not inside a word. A plural or possessive of the same word still matches in free text.
- Look through both packed lists for what people reach today with a part of a word, and say in this ticket what is lost.

## Proof

- `ketamine` gives 0 and `esketamine` 2, `filgrastim` 0 and `pegfilgrastim` 4, red before. `tbo-filgrastim` is another product, and its report doesn't count for `filgrastim`.
- Every drug that the two lists name, asked by its own name: found, before and after.
