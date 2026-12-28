# 1697 — A brand's interactions are found by its ingredient

Status: OPEN.

Milestone: 1.0.4

## Outcome

A brand whose record is a salt is asked by its ingredient too, so `get drug Coumadin interactions` lists what `warfarin` lists.

## Why

Replayed with 1.0.3 on December 28, 2026: `Coumadin`, `warfarin sodium` and `Synthroid` answer `absent`, every source `ok`. DDInter lists 864 interactions for `warfarin` and 664 for `levothyroxine`. An empty answer about interactions is the most dangerous one we can give. WHO's essential list answers 0 for `Coumadin` the same way.

## Cause

`with_aliases` (crates/biomcp-query/src/drug/alias_lookup.rs) tries the names that the found record states. For these brands that is the record of the salt, `warfarin sodium`, and the names of the ingredient itself are not among them. The name lookup of trials and articles already takes the salt off (`salt_base` in name_gather.rs); this older path doesn't.

## Change

- After a record's own names, `with_aliases` tries the ingredient without its salt, found the same way as for trials. If the record names its parent, that name counts too.
- Every source that uses the path gets it at once. List them in this ticket.
- An answer isn't `absent` when the ingredient behind the name couldn't be asked: it is `partial` and says so.
- The reply names the ingredient that it asked for.

## Proof

- The brand names of the 50 most prescribed drugs in the USA, each at DDInter: the same total as their ingredient, before and after. Any that still differ are explained.
- `Coumadin`, `Synthroid`, `warfarin sodium` as cases, red before.
- `Glucophage` and `Plavix`, which work today, answer as before.
