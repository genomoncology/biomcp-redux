# 1725 — The next page after a search without retracted papers can be sent as it stands

Status: COMPLETE.
Landed: 1078876ac29a4bb605b29cfae1f60e40da6f1955

Milestone: 1.1

## Problem

`search article "KRAS G12D pancreatic" --exclude-retracted --limit 3` finds 1,272 papers. The next page that the reply offers ends in `--retracted exclude`, and the command line refuses that: "Unknown option --retracted". The same with the call that sorts by citations. In the tool, the step goes missing. So a search without retracted papers has no second page.

The cause: the option is declared with two command-line switches (`x-cli-flags` in `article-search.json`), the reader of the command line knows them (`grammar/arguments.rs`), and the writer of the next call doesn't (`fields` in `spell.rs`). It's the only option of this kind today.

## The rule

A next call that carries an option with switches of its own writes the switch: `--exclude-retracted`, `--include-retracted`.

## Proof

- Fails first: the next page and the sort step after `--exclude-retracted`, in the command line and in the tool, sent as they stand, answer.
- One test for every option of every command: what the writer writes, the reader reads back as the same request. It must fail today for this option and for no other; if it finds another, name it here.
- No other next call changes by a character.

## Where this stands

- Done: `fields` in `crates/biomcp/src/spell.rs` now checks `x-cli-flags` and writes the matching switch (`--exclude-retracted` or `--include-retracted`) instead of `--<field> <value>`. Added the recorded case `tests/cases/article/filters/exclude-retracted.yaml` (using live recorded replies in `tests/replies/article/filters/exclude-retracted/`) covering page and citation-sort follow-ups in CLI and MCP, and added `grammar::reference::every_spelled_option_reads_back_as_the_same_request` covering all 512 options of all 59 commands with no hand-written exceptions.
- Proven red then green: before the fix, the recorded case failed on `--retracted exclude` (refused as `Unknown option --retracted`; page and sort steps missing in MCP) and the 512-option round-trip test failed solely on `search article --exclude-retracted`. After the fix, both pass, along with all 45 `biomcp` bin tests, 36 touched cases, 8 ratchets, `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `make compatibility-check schema-check`, and `site/scripts/gen-reference.mjs --check` (182 files match).
- Relatives and other sweep notes (left untouched to keep scope to `spell.rs` and leave all other next calls unchanged):
  - `crates/biomcp/src/grammar/options.rs` also ignores `x-cli-flags` and lists `"--retracted": "<include|exclude>"` in a refused `search article` correction's `options` map.
  - Under strict Rust `PartialEq` (all match on `Request` variant and canonical `rewrite::query_value`): `search diagnostic --firm` (`x-alias-of: manufacturer`, `#[serde(skip)] firm_typed`), `get drug` with an inferred non-default source (`#[serde(skip)] implicit_source`), `get phenotype` with explicit default `--limit 1` (omitted by `rewrite::query_value` as `None`), and `search pathway --fresh` / `get pathway --fresh` (command `--fresh` also sets global `fresh` on `Action::Run`).
- Not proved here: the full test suite and `make landing-gate` (run on landing).
- Assumed / got in the way: none.
