# 1500 — Field names never excuse text in the content-type guard

Status: OPEN.

## Outcome

The content-type guard's name rule excuses only numbers and flags. A string field on a BioMCP wrapper, including `Text`, `SourceText` and `Markdown`, passes only as a BioData type, through the request and local kinds, or with a `Type.field | REASON` line in `wrappers.txt`. The allowed word list keeps only number words, and aggregate wrappers get no name pass. This is section 5 of core's `sdlc/records/2026-12-12-allowed-name-audit.md`.

## Why

The guard decided by name and never checked the type, so 22 fields held publisher text without anyone stating a reason. Tightening the guard stops this from coming back.

## Starts from

`fields()` in `crates/biomcp/tests/ratchets/content_types.rs` and the constants above it; section 5's simulated effect, which is about 55 BioMCP-own string fields that each need one reason line. Lands last, after D1 to D3 and 1494.

## Keeps

Every numeric field that passes today. No reply change.

## Proof

The ratchets, with a proof test that a new `text` string field on a wrapper fails; the fast check.
