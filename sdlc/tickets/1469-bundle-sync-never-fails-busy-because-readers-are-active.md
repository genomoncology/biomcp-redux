# 1469 — Bundle sync never fails busy because readers are active

Status: OPEN.

## Outcome

`biomcp sync` of a bundle pair (WikiPathways and the other bundle stores) never fails with `local_error` `busy` because readers are active: the replacement waits its bounded turn and completes, and readers keep reading the old or new generation. The root cause is named, with the evidence, following `repos/agents/skills/rca.md`, since this case has now failed four times across tickets.

## Why

Landing gate m5:462 (tickets 1445 and 1455, neither touching pathways) failed only `pathway-wikipathways/concurrent-readers-during-pair-replacement`: `replacement failed Some(5)` with `"local_error":"busy"` from `biomcp.wikipathways-sync/5`. Earlier failures of the same case: 0255 (j14991), 0287 (j16003), and 0376 (j18227), which fixed the readers' side, not the writer's. The M5 had heavy file-event load at the time (Relay questions 885 and 890). A user who syncs while an agent reads would see the same failure; 1.0 ships every known fix.

## Starts from

- Starts from: the gate log (`ssh m5 'pueue log 462 --full'`, around the `cases` stage); `crates/biomcp/tests/runner/wikipathways.rs`; the bundle store's replacement path and its lock, deadline and journal handling; the records of 0255, 0287 and 0376; `sdlc/records/2026-11-05-cache-first-open-busy.md` for the SQLite busy pattern.

## Keeps

- Keeps: every deadline and the readers' guarantee from 0376; no retry loop added unless it is the bounded wait SQLite itself documents for this lock transition (as 0639 did); the case's assertions.

## Proof

- Proof: a deterministic case that makes the writer meet active readers and fails on main; the cause named with the line that returns Busy; the original case run 50 times, 4 in parallel, under load with no failure; the fast check.
