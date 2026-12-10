# 1456 — Connection-cap case and cache tests never fail by chance

Status: OPEN.

## Outcome

The hosted MCP connection-cap case and the library tests that read the reply cache pass every time on a loaded build machine, so a fast check or landing gate never fails on them by chance.

## Why

Two failures unrelated to the ticket under test on 2026-12-10, reported by the 1449 developer (Relay question 720): (1) `mcp-http/framing-resource-deadlines-and-shutdown` failed once with "fifth connection escaped connection cap" in fast check m5:407 and passed in m5:393 and m5:417 on near-identical code; (2) a focused run on another build host hit `Cache(Busy)` in about 11 adapter and types library tests, which passed on m5:405. A flaky check costs every team a rerun (`skills/throughput.md`).

## Starts from

- Starts from: the case's harness and how it opens and counts connections against the cap (timing, a connection still closing when the fifth opens); how library tests choose the reply cache path and whether parallel tests share one SQLite file; the job logs m5:407 and m5:405.

## Keeps

- Keeps: the connection cap and every deadline; what the case proves; the cache's locking behaviour in the product.

## Proof

- Proof: the cause of each failure named; the case run 50 times under load (four in parallel on a build host) with no failure; the cache tests run 20 times with full test threads with no Cache(Busy); the fast check.
