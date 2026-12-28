# 1704 — A Drugs@FDA row links to its page at FDA

Status: OPEN.

Milestone: 1.0.4

## Outcome

Every row of a Drugs@FDA search carries the link of its application's page at FDA.

## Why

A prompt that lists the new drugs of 2026 with "a link to its FDA page" works with 1.0.3, but no row has the link. The agent built all 60 from the application numbers. A link that an agent makes up by itself can be wrong, and nobody would see it.

## Change

- A row has the link of the application's overview page at FDA, made by the program from the application number, NDA, ANDA and BLA alike. It is there without being asked for, and `fields` can choose it.
- The application's own card and its approvals carry the same link, from one function. If they already have one, use that.
- A refusal of a column name names columns that work: in that run one error proposed `identity.url`, which then failed too.
- This is the first piece of 1690; the other answers follow there.

## Proof

- Ten rows from real replies, NDA and BLA: each link opened once shows the application it stands beside.
- `drug search` with `approved_from` 2026-01-01 and `fields` for name, company, date and link: accepted at the first try.
- The reply grows by less than 5 percent.
