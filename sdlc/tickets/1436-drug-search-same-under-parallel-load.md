# 1436 — drug-search-same-under-parallel-load

Status: OPEN.

## Outcome

A drug name search gives the same status and the same source rows whether it runs alone or beside other calls, and no source appears twice in one reply's source list with different states.

## Why

In the [2026-12-09 spot check](../records/2026-12-09-terra-spot-check.md) (fault 4), `search drug Pepaxto --source openfda-label`, sent as one of five parallel calls, replied `partial` with "name lookup ran out of time" and listed MyChem and ChEMBL each once as `ok` and once as `skipped` with `deadline-exceeded`. The same call alone on 2026-12-04 replied `complete`. Ticket 1431 promised the same drug answer under load. Same question, same answer is the 1.0 rule (ticket 1405).

## Starts from

- Starts from: ticket 1431 and its section of `sdlc/records/1420/resolver-design.md`; the name lookup deadline (`drug_name_lookup_seconds`) and how the resolver records source states in `crates/biomcp-query/src/drug/resolve/`; the same-question sweep in the nightly live check. First reproduce it: run the search for Pepaxto, Exkivity, Truseltiq and Aliqopa five at a time and alone, and record both.

## Keeps

- Keeps: when a name source truly cannot answer in time the reply stays `partial` and says so; no time limit is raised to make the case pass, unless the reproduction shows the limit itself is what 1431 set wrongly, in which case say so in the handoff and let the PM decide.

## Proof

- Proof: a controlled case with a slow name source showing one row per source; the live parallel probe above recorded in the ticket with equal statuses alone and together; the landing gate.

Depends on: 1433
