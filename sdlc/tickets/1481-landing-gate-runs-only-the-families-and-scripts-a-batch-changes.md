# 1481 — Landing gate runs only the families and scripts a batch changes

Status: OPEN.

## Outcome

A landing whose change stays inside one or a few families runs only those families' cases and library tests, and runs the Python script tests and release tests only when the change touches what they check. A typical single-family landing gate takes under 20 minutes instead of about 41. The backstop and the final release still run everything.

## Why

Jarvis asked for the gate's cost by stage (question 1338). Gate m5:720 (ticket 1475, 8 changed paths, all FAERS) took 2453 s:

- cases: 713 s, for 1,793 cases
- script tests: 538 s
- other pre-job work (lint, ratchets, tools): about 390 s
- changed library tests: 317 s
- release tests: 120 s
- secrets: 96 s
- site build: 52 s

All other stages were under 40 s each.

It ran every case (`check-paths ... checks=all cases=all`) because the path map (1453) knows adapter folders but not the per-family modules in `crates/biomcp-query/src/`, `crates/biomcp-types/src/` and `crates/biomcp/tests/runner/`. So `adverse_event.rs`, `adverse_event/oversize.rs`, `biomcp-types/src/adverse_event/query.rs` and `tests/runner/faers_search*.rs` each select everything. Separately, the landing gate runs the script tests (538 s) and the release tests (120 s) on every landing, whatever changed. The build-efficiency skill (repos/agents/skills/build-efficiency.md) says a landing runs a short gate and the backstop runs the full suite.

## Starts from

`scripts/check-paths.json` and `scripts/check_paths.py` (1453), `scripts/landing_gate.py` and the `pre-job` target in the Makefile.

1. Map each family's query, types and runner modules to that family's case folders and library tests, as the adapter folders are mapped. Keep genuinely shared modules on `all`.
2. Make `script-tests` a path-selected stage: `scripts/**`, the Makefile and `sdlc/relay.json`.
3. Make `release-tests` a path-selected stage: release, packaging and schema-release inputs.
4. Keep the cross-adapter-caller and protocol-trial rules 1453 added.

## Keeps

- Secrets, rights, audit and the docs and public-name check still run at every landing.
- An unmapped path still runs everything.
- The backstop (`make full-suite`) is unchanged.
- No case is skipped when its family changed.

## Proof

- `scripts/test_check_paths.py` cases for the new rules, including 1475's eight paths, which must select only adverse-event cases plus docs and site.
- One gate on a real single-family batch: per-stage times before and after, stated in the ticket.
