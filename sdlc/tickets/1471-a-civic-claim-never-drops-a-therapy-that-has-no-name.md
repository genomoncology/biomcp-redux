# 1471 — A CIViC claim never drops a therapy that has no name

Status: OPEN.

## Outcome

A CIViC claim whose therapy arrives without a name still shows that therapy in the claim's statement, by its CIViC ID, and never silently drops it.

## Why

Found in the review of ticket 1458: on main, `claim_statement.rs` leaves out a therapy with no name. CIViC normally gives names, but a missing publisher value must never drop data (wave 1 lesson 1; Ian, 2026-12-08: a reply complete for the wrong thing is a bug).

## Starts from

- Starts from: `claim_statement.rs` in the CIViC adapter; the CIViC therapy record and its ID field.

## Keeps

- Keeps: statements for therapies that have names unchanged.

## Proof

- Proof: a synthetic case with a nameless therapy whose statement shows its ID (fails on main); the fast check.
