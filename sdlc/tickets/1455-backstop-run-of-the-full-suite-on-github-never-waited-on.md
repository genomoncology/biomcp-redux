# 1455 — Backstop run of the full suite on GitHub, never waited on

Status: OPEN.

## Outcome

A backstop run, the full suite on landed main, runs on GitHub Actions for core and BioData when the PM (later Relay) starts it, and nobody waits on it. A failure reaches the PM with the failing tests and the commit range.

## Why

Ian, 2026-12-10 (`repos/agents/instructions/decisions/2026-12-10-backstop-runs.md`): after every 10 landed tickets or 24 hours with a landing, run the full suite on landed main; public repos run it on GitHub, capped at a few runs per repo per day. A release needs a green backstop at its commit.

## Starts from

- Starts from: Relay's backstop support (relay/0101, `repos/relay/docs/agents.md`): an optional `backstop` entry in `sdlc/relay.json` with target `github:<workflow>` for public repos, `everyLandings` 10, `everyHours` 24, `maxPerDay` a few; Relay triggers it after landings and asks the PM on failure.

- Starts from: the existing workflows in `.github/workflows/`; the full-suite Make target; BioData's `make gate`; the 2026-10-17 GitHub decision it amends (658 runs in a day once rate-limited the API).

## Keeps

- Keeps: no workflow runs on push or pull request or on a schedule; only a manual dispatch; secrets none; a concurrency limit of one run per repo.

## Proof

- Proof: the workflow in core and in BioData; one dispatched run on each landed main, green or with its failures ticketed; the docs check.
