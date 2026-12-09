# 1433 — combination-names-without-commas

Status: OPEN. Release-blocking.

Milestone: 10

## Outcome

`get drug "Exforge HCT"` is `partial` naming amlodipine, valsartan and hydrochlorothiazide, not `complete` on hydrochlorothiazide. A source ingredient list written as "A B and C" with no commas splits into its parts only when every part is a drug record's own name (the 1426 split rule), so a multi-word drug name is never broken up. Other three- and four-ingredient brands are probed the same way.

## Why

The 1431 review found it (predates 1431): MyChem's rows read "amlodipine valsartan and hydrochlorothiazide", the combination split fails and the reply says complete on one ingredient. Complete for the wrong thing is a proxy bug (Ian, 2026-12-08).

## Proof

- Proof: a saved-reply case for Exforge HCT failing on main; a live probe of 20+ multi-ingredient brands with none `complete` on one ingredient; `make landing-gate`.

## Starts from

- Starts from: `crates/biomcp-query/src/drug/resolve/combination.rs` and the 1431 section of `sdlc/records/1420/resolver-design.md`.
