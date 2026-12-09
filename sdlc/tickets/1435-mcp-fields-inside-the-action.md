# 1435 — mcp-fields-inside-the-action

Status: OPEN.

## Outcome

An MCP tool call that puts `fields` inside the action object, as in `trial {"action":"get","get":{"id":"NCT04657003","section":"flow","fields":["record","data.title"]}}`, returns the same projected reply as the call with `fields` beside `action`. The published tool schemas and help show one documented place and accept both.

## Why

Three different models have lost calls to this in three evaluation rounds (2026-12-03, 2026-12-04, and five calls in the [2026-12-09 spot check](../records/2026-12-09-terra-spot-check.md), fault 2). Every other option lives inside the action object; the client rejects the call from the published schema with "get.fields: unknown field" and no hint.

## Starts from

- Starts from: the typed MCP catalog and its input schemas under `crates/biomcp/src/mcp/`, the typed dispatch that turns a tool call into a CLI call, and the tests `typed_dispatch.rs` and `typed_output_schemas.rs`.

## Keeps

- Keeps: `fields` beside `action` keeps working; giving different `fields` in both places is a usage error that says so; the catalog stays within its size limit without raising it; the CLI is unchanged.

## Proof

- Proof: a case through the MCP entry point for the call above that fails on main; a case for the conflicting-values error; the catalog size check; the landing gate.
