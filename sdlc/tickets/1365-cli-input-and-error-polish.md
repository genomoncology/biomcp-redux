# 1365 — cli-input-and-error-polish

Status: OPEN.

Milestone: 10

## Outcome

- `get gene BRAF bogussection` is refused before any network call, naming the unknown section, instead of querying sources for a gene named "bogussection" and exiting 0 as partial. Inputs that look like flags, and a bare `-`, are refused the same way.
- Errors name the path, the value and the fix:
  - a missing or broken config file names its path;
  - empty input to `key set` says what's missing;
  - a failed `skill install` names the path;
  - an unknown command repeats the mistyped word and suggests the nearest one.
- Bare `biomcp` prints a short usage line and the help pointer, not the 7 KB catalog.
- The retired-command suggestions are correct; for example, `cache clear` points to `store clean`.
- A slow first-time download prints one notice on stderr, and so does `serve` waiting on a terminal.

## Why

These are the polish findings of the pre-1.0 CLI guidelines review ([record](../records/2026-12-02-cli-guidelines-review-before-1-0.md)). The section-as-gene case also returns a wrong `partial` result.

## Proof

- Proof: an outside-in CLI case for each bullet, with a witness on the current code.

## Starts from

- Starts from: argument parsing for get, the config loader, `key set`, `skill install`, the root command, the retired-command table, and the first-read path.

## Keeps

- Keeps: help never touching the network; quiet piping into `head`.

## Defers

- Defers: shell completions and a man page, which are not 1.0 work.

## Changes

- Changes: the CLI parsing, messages and cases.
