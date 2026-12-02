# 1362 — reader-upgrade-guide-and-readme-front

Status: OPEN.

Milestone: 10

## Outcome

- A reader-facing upgrade page for 0.9 users lists each changed command as old command, new command and why, with no planning terms such as "parity ledger", "slice" or "ruling". The README, changelog and release notes link to it instead of `sdlc/planning/upgrade.md`.
- The README opens with install, then one example with its output, then a link to biomcp.org. The deep reference paragraphs (keys, proxies, drug-name expansion, bundle sync) move to `docs/configuration.md` or `docs/cautions.md`. Terms such as "source notices", "pool" and "replay" are defined where they first appear, or not used.

## Why

The pre-1.0 docs review graded the docs that ship from main D (17 of 30). Pointing 0.9 users at a planning record blocks 1.0, and the README scored 1 of 3 on findability, clarity and one goal per page ([record](../records/2026-12-02-docs-review-before-1-0.md)).

## Proof

- Proof: `make docs-check` passes; every README example still replays from its recording.
- Proof: no README, changelog or release-note link points into `sdlc/`.

## Starts from

- Starts from: `README.md`, `CHANGELOG.md`, the release notes, `sdlc/planning/upgrade.md`, `docs/`.

## Keeps

- Keeps: replayed README examples; 0397's Develop paragraph and 0400's proxy sentence facts, which 0401 relies on.

## Defers

- Defers: the docs site refresh, which 0401 owns. Coordinate the upgrade page so the site can serve the same text.

## Changes

- Changes: `README.md`, `CHANGELOG.md`, the release notes, a new `docs/upgrade.md`, and `docs/configuration.md` and `docs/cautions.md`.
