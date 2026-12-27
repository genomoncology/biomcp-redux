# 1679 — The configuration page is right about refreshing and the drug name limit

Status: COMPLETE.
Landed: 3d7c912169ea1c4f4365c3efe18b177f91571c87

## Outcome

The configuration page says correctly which stored copies a read refreshes, and what `drug_search_name_limit` limits.

## Why

Two statements in `docs/configuration.md` are wrong:

1. "Reads never refresh a stored copy." HGNC and ClinGen reads do, once the copy is past its refresh date (`prepare_rows` in `crates/biomcp-fetch/src/bundle/read.rs`). `docs/cautions.md` already says so. Every other bundle is read through `stored_rows`, which never refreshes, so the same sentence is right on the pages for those sources.
2. `drug_search_name_limit` "sets the most names one trial or article search sends". Official names go first and pass a lower limit, up to ten of them (`capped` in `crates/biomcp-query/src/drug/name_fit.rs`; `tests/cases/search/drug-names/official.yaml` shows it with a limit of 2). The settings table calls it a maximum too.

## Change

- `docs/configuration.md`: both statements. For refreshing it now links to the caution instead of repeating it.
- `docs/cautions.md`, Local bundles: the review found that it left out `--fresh` for FDA's companion diagnostics and the hosted schedule for other copies.
- `site/src/data/config-settings.yaml` and `site/src/content/docs/reference/settings.md`: the one-line description of `drug_search_name_limit`.

No code changes. It goes out with the next normal update.

## Proof

- `make docs-check` passes.
- A reader who did not write the text checks each new sentence against the code named above.
