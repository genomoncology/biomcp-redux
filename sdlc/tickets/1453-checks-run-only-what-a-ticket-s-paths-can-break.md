# 1453 — Checks run only what a ticket's paths can break

Status: OPEN.

## Outcome

A ticket's developer check and its landing gate run only the checks that cover the paths it changed. A change only under `sdlc/` or docs runs no build; a change in one adapter runs that adapter's cases, the shared guards and the lints, not the whole suite. The full suite still runs in the backstop run on landed main.

## Why

Ian, 2026-12-10, through Jarvis (`skills/project-manager.md`, "Throughput across all teams"): test what the change can break, and be a good neighbour on shared machines. Today every core fast check runs about an hour on the build machine whatever the ticket touched, and a landing gate longer.

## Starts from

- Starts from: the `handoff-check` and `landing-gate` Make targets and what they run; ThinkThen's `scripts/gate-paths.json` and how its gate reads it; the crate and case layout under `crates/` and `tests/cases/`.

## Keeps

- Keeps: every check that runs today still runs for some path; anything not mapped runs everything; the docs check and public-name check always run.

## Proof

- Proof: the map file and its reader with tests; a timed fast check on a docs-only change, an adapter-only change and a shared-type change, before and after; a deliberately broken adapter change still fails its mapped check; the fast check.

## Added 2026-12-11

Any change under `site/`, or to text the site generates pages from (source cautions, help, reply schemas), runs `make site-build` in the fast check. Landing gate m5:584 failed because 1465 edited `site/src/data/source-cautions.md`, its fast check never ran site-build, and the generated openFDA page went stale; the 1470 backstop failure was the same class.
