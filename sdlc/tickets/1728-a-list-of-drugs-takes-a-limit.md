# 1728 — A list of drugs takes a limit

Status: COMPLETE.
Landed: 8e1f52942b138991276de6ae867cb187cbfcef54

Milestone: 1.1

## Problem

A list of drugs refuses a limit, though the call has only one meaning. On December 31, 2026, three of three measured agents that had BioMCP's tools began with these calls, and each was refused:

- `search drug --target KRAS --limit 50`
- `search trial --intervention KRAS --drugs --limit 100` (once with `--keyword`, once with a query)

`--limit` with `--drug-stages` is refused in the same way. The refusal offers the call without the limit, so each agent lost a call or two.

## Wanted

One rule: **on a list of drugs, `--limit N` gives at most N drugs a page.**

- It holds for `search drug --target`, `search trial --drugs` and `search trial --drug-stages`, on the command line and in the tools.
- The page of 18,000 characters stays the upper bound. If fewer than N drugs fit, the page holds what fits, and the `page` sentence says how many of how many, as today.
- The next page carries the same limit.
- Without a limit, every reply stays the same to the letter.
- `--offset` stays refused: these lists go on with `--next-page`.
- A limit of 0 or one above what other searches take is refused as there.

## Proof

- Fails first: the three calls above, on the command line and as a tool call.
- `--limit 5` gives five drugs, and its next page gives the sixth to the tenth.
- `--limit 100` for KRAS's 92 drugs gives today's first page.
- Today's cases of the three lists pass unchanged.

## Where this stands

Built and reviewed on December 31, 2026. In the review the pages of a target's drugs and of a trial search's drugs followed on without a gap or a repeat, live, also for `--keyword` and a plain word.

- The function that cuts the pages of the three lists also stops at the limit, and the next call carries it. A given limit of 10 counts too, though other searches use 10 without one.
- The refusal of `--limit` is gone from the three lists. Another refused option, such as `--offset`, still gives a corrected call, which now keeps the limit.
- `search drug` takes at most 50, so `search drug --target KRAS --limit 100` is refused as in other drug searches and offers 50. The first page of KRAS's 92 drugs holds 87.
- Three existing cases held the refusal this ticket ends; those steps are gone or now expect the kept limit. The others pass unchanged.
- Not proved: a page where fewer drugs fit than the limit asks for. No recorded reply has one.
