# 1756 — A European brand of several drugs is named with all of them

Status: OPEN.

Milestone: 1.1
Reader: yes, because one ingredient shown alone passes for the whole product.

Worth: A, wrong in 1.0.4.
Files: `get drug` and its card, `crates/biomcp-adapters/src/ema`, cases

## Outcome

A brand that holds several active substances is named with all of them, or the reply says that it may not name all.

## Problem

Read on January 1, 2027, 1.0.4 and main alike, over 97 combination medicines whose contents two readers wrote down from the publishers: 73 name every ingredient. 13 open nothing: Kaftrio, Nustendi, Eurartesim, Seretide, Targin, Inegy, Tazocin, Combodart, Vyxeos, Novolin 70/30, MMR II, TMP-SMX, S-1. 11 open a card, `complete`, that doesn't name all: Teysuno (only gimeracil), Dovobet (calcipotriol), Madopar (benserazide), Phesgo, HyQvia, Herceptin Hylecta, Boostrix, Celestone Soluspan, co-trimoxazole, Alka-Seltzer, Dolo-Neurobion.

## Change

- Where EMA's list of medicines, already a source here, gives the asked brand several active substances, `get drug` names them all, with a call for each; a brand that nothing else opens is opened by it.
- The join is EMA's own row for the brand: its name and its active substances as EMA prints them. No table kept by hand, no word list.
- For the 11: none is left without a word. Where no source here states the contents, the reply says that other ingredients may be missing and is not `complete`.
- A brand that EMA doesn't list and no other source opens stays as today.

## Proof

- Red first: Teysuno, Phesgo, Kaftrio, Nustendi.
- The whole source: every medicine of EMA's list with more than one active substance, from EMA's rows: each is opened and names each substance; counts before and after.
- The 24 above, before and after; nothing changes for the 73.
- Every single-substance medicine of EMA's list answers as before (a count, and each that differs).
- No reply loses a field; `make compatibility-check` passes.

## Where this stands

Said back before the code (January 2, 2027):

- What changes: a `get drug` at the default source asks EMA's list of medicines for the typed brand's own row where nothing opened, where only a product row opened, or where a record opened under a name that is not its own and FDA's listing knows no such product. Where that row's `active_substance` holds several values, which EMA separates with semicolons, the reply names them all, offers a call for each and is partial.
- What gets deleted: nothing.
- What proves it: the case `tests/cases/drug/ema-brand-substances.yaml`, and every human medicine of EMA's file of December 31, 2026 asked by its name, before and after.

