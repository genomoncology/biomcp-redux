# 1356 — typed-mcp-catalog-size

Status: OPEN.

Milestone: 10

## Outcome

The typed MCP catalog (`serve --tool-mode typed`, the full catalog the hosted service uses) costs no more tokens than the 2026-11-07 entity tool map measured, about 19,400 o200k tokens, or a recorded PM ruling says why it is larger. A case fails when it grows past its ceiling.

## Why

On main c010d5be4, `tools/list` for the full typed catalog is 205,558 bytes for 18 tools; the single-tool default is 12,981 bytes and the compact typed catalog 1,311. The 2026-11-07 record (`sdlc/records/2026-11-07-entity-tool-map.md`) measured 19,405 tokens for the map's 17 tools. An MCP client that loads every tool, such as the `arm-m` eval setup or a chat client without tool search, pays this on every turn, and the 1.0 bar is efficient tools.

## Proof

- Proof: measure the typed catalog in o200k tokens on c010d5be4 and name the parts that grew (descriptions, enums, repeated schemas).
- Proof: a `tools/list` case with a token or byte ceiling for the typed full catalog, passing after the change, with every tool's actions and options still listed.
- Proof: focused checks through `pm job`.

## Starts from

- Starts from: the typed tool generator and the 2026-11-07 entity tool map record.

## Keeps

- Keeps: every action and option reachable; per-tool description ceilings; compact and single modes.

## Changes

- Changes: the generated typed tool schemas and descriptions.
