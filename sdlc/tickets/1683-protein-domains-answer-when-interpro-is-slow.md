# 1683 — Protein domains answer when InterPro is slow

Status: OPEN.

Milestone: next release

## Outcome

A question about a protein's domains gets its answer when InterPro is slow, and a person never waits without need.

## Why

InterPro has 8 seconds to answer (`crates/biomcp-adapters/src/interpro/mod.rs:19`). On December 27, 2026, about four in ten domain questions failed at that limit for twenty minutes. On December 28 seven of eight did. Asked directly, InterPro then took 9 to 32 seconds, or answered 503 after 15 to 31 seconds. With a limit of 45 seconds, five of six questions worked: 4 seconds, 25 and 32, and two came from the store.

## Change

- **Measure first.** At three times of day, 20 proteins each, asked one at a time: how long InterPro takes and how often it refuses. The limit follows from that, not from this ticket.
- InterPro declares its own longer deadline and command budget, as VAERS and Monarch do (0909 and 0912). No other source's limit changes.
- **A saved copy first.** If the store holds an older reply for the same question, the answer comes from it as soon as InterPro is slow, with its date, and is marked as today's fallback is. Find out why that didn't help on December 27: whether nothing was stored, or the fallback came too late.
- A question about several sections isn't held up by InterPro: the others come back as they do now.
- A 503 is reported as the source's refusal, with what to do next, not as our deadline.

## Not in this ticket

More requests at once to InterPro, a bulk copy of InterPro, and the limits of other sources.

## Proof

- The measurements, with date and time.
- A replayed reply that takes longer than 8 seconds is answered, on the command line, in local MCP and in hosted mode. Red before the change.
- A stored older reply is served when InterPro is slow, with its date.
- A question to `protein get` with several sections takes no longer than before when InterPro doesn't answer.
- What a calling app sees while it waits is written down: whether progress is sent, and that the hosted sign-in layer's own time limit is longer than this budget.
