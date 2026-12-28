# 1692 — Main names 1.1.0 and 1.0.x has its own line

Status: COMPLETE.
Landed: e9df6a0a76159a200a71c33e02f4d8d23b606858

Kind: release.
Milestone: 1.1

## Outcome

Main names version 1.1.0, and its reply formats are compared with those of the published 1.0.3. Fixes for 1.0.x are made on main and brought to the branch `release/1.0.x`, which begins at 0ec8db6441, the commit whose files are exactly those of the public tag v1.0.3.

## Starts from

da20f22fdc (1671) did the same for 1.0.3. The schema baseline is 1.0.3's own already.

## Decisions

- Ian, December 28, 2026: the next release with new abilities is 1.1, and a line for 1.0.x stays open for bugs.
- A fix is made on main and brought to `release/1.0.x`. Main is never merged into it.
- Ian, December 28, 2026: a bug is where something that exists answers wrong, misleads, drops something or refuses what it could do; it goes into 1.0.x. What BioMCP couldn't be asked before is 1.1.
- In 1.0.x a field may be added to a reply. None is removed, renamed or given another meaning.
- `docs/development.md` says this in "Publish an approved release".
- The changelog gets a 1.1.0 heading without a date.

## Keeps

Every reply and every schema, apart from the version number.

## Proof

The version cases fail before and pass after. `make schema-release-check` compares with 1.0.3 and passes.

## Where this stands

The version is 1.1.0 in the workspace, its path pins, the eight locked workspace packages, the plugin, citation, Zenodo, site data, the 0.9 upgrade map, the recipes and the recordings for version, server health, MCP initialization and skill installation. The changelog heading and the citation have no date. The schema baseline stays 1.0.3's own.

What still says 1.0.3 means the published release, the dependency httpdate, or a file name of the GWAS Catalog in `scripts/weekly_reach_census.py`.
