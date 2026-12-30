# 1712 — An empty article search offers Europe PMC

Status: COMPLETE.
Landed: 94d140b7b4806236e6753d94ab9a2021bb0554e1

Milestone: 1.1

## Outcome

When an article search for a drug finds nothing at PubMed, the reply offers the same search at Europe PMC, which also reads the text of open articles.

## Why

New drugs often have only a company code, and the first articles that name them do so in a table, not in the title or abstract. On December 29, 2026, `search article "HRS-7058"` found 0 at PubMed. With `--source europepmc` it found 2, one of which says "KRAS G12C Inhibitor (small-molecule)". The same for HMPL-A830 (0 and 1), INV-8989 (0 and 2) and BPI-572270 (0 and 1); GFH276 gave 1 and 4. The reply never mentions the other source.

## Change

- A search that finds nothing at PubMed has a `next` call with the same words and `source` europepmc, and one sentence says why: Europe PMC also searches the full text of open articles.
- For any words, not only for drugs of one target.
- Nothing is asked at Europe PMC without the reader's wish: no new request, no slower answer.

## Not in this ticket

Joining both sources. Showing the sentence that names the drug.

## Proof

- HRS-7058 and HMPL-A830 with recorded replies: the offered call, sent as it stands, finds the article.
- A search that finds something, and one at Europe PMC itself, stay as they are.

## Where this stands

- What changes: any article search where PubMed answers with 0 hits (`total == 0`, Europe PMC not already searched and not disabled) offers the same search with `--source europepmc` in `next` and adds one sentence on PubMed's source outcome explaining that Europe PMC also searches the full text of open articles (`crates/biomcp-query/src/article/next.rs`, `crates/biomcp-query/src/article/page.rs`).
- What gets deleted: nothing.
- What will prove it: recorded live cases (`tests/cases/article/search/zero-pubmed-europepmc.yaml` and its recordings under `tests/replies/article/search/zero-pubmed-europepmc/`) covering HRS-7058, HMPL-A830, quoted `"HRS-7058"`, non-hyphenated text, structured selectors, typed MCP follow-ups, and negative controls (non-empty PubMed, Europe PMC itself, `pubmed,europepmc`, and disabled Europe PMC), failing on main and passing on this branch.

### Today's live behavior on main

Running `biomcp` built from main live on 2026-12-30 showed a disagreement with the ticket's description of today's behavior:
- Unquoted hyphenated drug codes (`HRS-7058`, `HMPL-A830`, `INV-8989`, `BPI-572270`) already hit the hyphenated-name fallback (ticket 1575), so on main today they already emit `next[0]` with `--source europepmc` and a notice `"Try Europe PMC for full-text mentions, or check ClinicalTrials.gov for the trial."` (which does not say that Europe PMC searches the full text of open articles and assumes a trial).
- Quoted `"HRS-7058"`, non-hyphenated terms (`GFH999999`), and any empty PubMed search without an unquoted hyphenated name-number token offer no Europe PMC `next` call and no notice mentioning Europe PMC.
- `GFH276` finds 1 article at PubMed (4 at Europe PMC) and offers neither notice nor Europe PMC.

### Places and input forms of this kind

All article search follow-ups are built in one place (`crates/biomcp-query/src/article/next.rs::search`, called from `crates/biomcp-query/src/article/page.rs::finish`). Input forms to cover:
- Unquoted hyphenated code (`HRS-7058`, `HMPL-A830`) via CLI and typed MCP.
- Quoted code (`"HRS-7058"`) where PubMed's hyphen fallback does not run.
- Non-hyphenated plain text (`GFH276 RAS`) via CLI and typed MCP.
- Structured selectors (`--drug`, `--disease`, `--limit`) preserved in the offered Europe PMC call.
- Non-empty PubMed search (`GFH276`), empty Europe PMC search (`--source europepmc`), combined `--source pubmed,europepmc`, disabled Europe PMC (`--disable-sources europepmc`), and failed PubMed (must never count as empty).

### Done and checks

- Implemented in `crates/biomcp-query/src/article/next.rs` and `crates/biomcp-query/src/article/page.rs`, rebased onto `origin/main` after ticket 1718 landed.
- Red proof on main: `article/search/empty-pubmed-europepmc.yaml` failed on step 1 (missing the open-full-text Europe PMC notice); live runs on main also lacked any Europe PMC `next` call or notice for quoted `"HRS-7058"`, `"GFH276 RAS"`, and `--drug GFH276 --disease cancer --limit 3`.
- Green checks passed: `article/search/zero-pubmed-europepmc.yaml`, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `make ratchets`, workspace library tests (`biomcp-types`, `biomcp-fetch`, `biomcp-adapters`, `biomcp-query`, `biomcp-decode`, `biodata-convert-example`, and all 44 `biomcp --bin biomcp` tests including `grammar::reference::reference_matches_grammar`), `make compatibility-check schema-check rights docs-text-check`, `site/scripts/gen-reference.mjs --check` (181 files match), `release/secrets.py`, and `public-scan --diff origin/main` (0 findings).
- Case groups (`article`, `mcp`, `help`, `next`, `schema`, `fields`, `sections`, `section-fields`): 694/697 passed in the batch run; `mcp-parity/mcp/typed/diagnostic-get.yaml` passed on retry at `--test-threads 1`.
- Not proved here: `mcp-hosted/pdf-read-cap` and `mcp-hosted/pdf-waits-for-a-short-read` hit the fixed FDA PMA PDF read time limit under shared build-host CPU load; a synthetic failed-PubMed empty-search case was not added (failed PubMed is guarded by requiring `state` in `Ok | Stale` and `count == Some(0)`); the full landing gate runs at landing.
- What got in the way: the initial case filename (`empty-pubmed-europepmc.yaml`) sorted before `synthetic-four-term-short.yaml` and changed auto-harvested `--disease`/`--drug` help examples in `docs/reference/commands.md`; renaming it to `zero-pubmed-europepmc.yaml` kept all generated docs identical.

### Found while proving it

An empty search for a tracer name with brackets (`[18F]FDG zzzz`, `[177Lu]Lu-PSMA-617 zzzz`) failed with `bad-reply` instead of "0 found", in 1.0.4 too. PubMed adds a lone `[` to its messages when it drops that character and runs the rest; it does so beside full answers as well (51,226 for `[18F]FDG`). BioMCP took every message but "No items found." for a refused search. A lone bracket no longer counts as one; "Wrong subquery #1" still does.
