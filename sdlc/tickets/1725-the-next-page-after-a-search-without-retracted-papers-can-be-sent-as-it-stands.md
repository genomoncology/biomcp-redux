# 1725 — The next page after a search without retracted papers can be sent as it stands

Status: OPEN.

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
