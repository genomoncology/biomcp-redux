# 1392 — docs-link-in-json-help-and-errors

Status: OPEN.

Milestone: 10

## Outcome

JSON help (the default help format) carries the same docs link the Markdown help already shows, and error replies (the JSON error envelope on stdout) carry a docs link for the command or topic they concern, so an agent that only reads JSON can reach the documentation. The links point at the published docs site paths the site build generates. The change is additive to the help and error schemas; the stderr line and exit codes don't change.

## Why

The 1.0 docs reviews of 2026-12-03 (both rounds) list it among the top fixes: Markdown help links to the docs, JSON help and errors don't, and JSON is the default output agents read. It was also on the PM's 1.0 leftovers list ("plain JSON help has no docs link").

## Proof

- Proof: on main, `biomcp help get gene` (JSON) and a usage error such as `biomcp get gene` with no ID carry no docs link; after the change both do, CLI JSON and typed MCP.
- Proof: a check that every docs link in help and errors names a page the site build produces.
- Proof: `make handoff-check` through `pm job` on the handed-off revision, including the schema compatibility check.

## Changes

- Changes: the help and error builders, their schemas, and cases.
