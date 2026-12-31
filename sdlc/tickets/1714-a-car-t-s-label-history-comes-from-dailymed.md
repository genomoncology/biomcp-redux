# 1714 — A CAR-T's label history comes from DailyMed

Status: COMPLETE.
Landed: eea4354b86f5aa9180b5893d2da2de06bc4081ff

Reason: Landed without its code on December 30: the branch had not been pushed

Milestone: 1.1

## Problem

`get drug yescarta --section label-history` answers `partial` with no versions. The history is built from Drugs@FDA's submissions, and Drugs@FDA leaves out what FDA's biologics center (CBER) approves: CAR-T, gene and cell therapies, vaccines, blood products. So nobody can ask BioMCP when Yescarta's boxed warning on T cell malignancies came. A reader named exactly that case in public.

DailyMed holds the versions openly. Read on December 29, 2026:

- `https://dailymed.nlm.nih.gov/dailymed/services/v2/spls/SETID/history.json`: for Yescarta version 23 (August 17, 2026) back to the first ones, each with its date. Numbers can be missing: 19 is.
- `https://dailymed.nlm.nih.gov/dailymed/getFile.cfm?setid=SETID&type=zip&version=N`: that version's label as XML in a zip, about 440 KB, 0.25 seconds. The warning first stands in version 15 (published April 26, 2024, label dated April 19) and not in 13 or 14.

## Wanted

- When Drugs@FDA doesn't hold the product, `label-history` lists DailyMed's versions: number, date published, the label's own revision date where it has been read, and the link to that version.
- `--find` works on them as it does today: it names the first version that holds the words and the last that doesn't. It says between which versions it looked, and `partial` when some couldn't be read.
- DailyMed's first version is not FDA's first approval: the reply says from when DailyMed's history reaches.
- Drugs that Drugs@FDA holds answer as today.
- Few downloads: search by halves only if the words, once there, stay; else read from the newest back. Bounded by time and size like every other source.

## Proof

- Yescarta with the T cell malignancy warning: first in version 15, not in 14.
- One more CBER product, one with a single version, and one drug that Drugs@FDA holds, unchanged.
- A version that can't be read: `partial`, named.
- Requests, seconds and peak memory in the ticket.

For 1.1, after 1687, 1684 and 1711; it moves to the next release if those need the time.

## Where this stands

- Changes: when Drugs@FDA does not hold a product, `label-history` reads DailyMed's SPL history and archived version zip XMLs (listing versions with number, publication date and link; offering whole-word title-prefix matches such as Fluzone as choices without opening, and citing DailyMed with count 0 on `absent`; searching with `--find` via the shared `HistorySearch` trait by halving when words stay or walking newest-to-oldest when removed, reporting the label's own revision date where read, the version range searched, DailyMed's history reach, and `partial` with named unread versions—reporting zip timeouts as `not-fetched`—when any fail). Drugs that Drugs@FDA holds stay unchanged.
- Deletes: nothing.
- Proves it: recorded outside-in cases (`tests/cases/drug/label-history-dailymed.yaml`, `tests/cases/drug/label-history-dailymed-unread.yaml`, and updated `tests/cases/drug/label-history-omitted-section.yaml` for Altuviiio) for Yescarta (`label-history` and `--find "T cell malignancies"` matching SPL v15 and not v14, plus BLA125643), Abrysvo (`--find "Guillain"` matching SPL v11 and not v10), single-version Gintuit (`SPL v2`), prefix-choice Fluzone (6 sets), an unlisted name citing DailyMed on `absent`, an unreadable version (`partial`, naming `SPL v14` damaged and `SPL v13` not-fetched), unchanged Drugs@FDA cases (Aimovig, Xeljanz, Olumiant, Rinvoq, Livalo), plus `history_search_tests.rs` verifying DailyMed newest-back vs Drugs@FDA oldest-forward removed-text walk orders without zips.

### Live measurements (cold cache, debug binary, 2026-12-30)

- `get drug yescarta --section label-history`: 4 requests, 1.57 s, 101.9 MiB peak RSS (6,596 bytes JSON; 21 versions `SPL v23` back to `SPL v1`).
- `get drug yescarta --section label-history --label-section boxed_warning --find "T cell malignancies"`: 14 requests (10 zips), 4.81 s, 109.3 MiB peak RSS (3,794 bytes JSON; `SPL v15` published 2024-04-26 / label dated 2024-04-19, `before` `SPL v14` published 2024-03-18 / label dated 2024-03-07).
- `get drug yescarta --section label-history --find "T cell malignancies"`: 14 requests (10 zips), 4.78 s, 109.0 MiB peak RSS (3,924 bytes JSON; `SPL v15` in `boxed_warning`, `before` `SPL v14`).
- `get drug BLA125643 --section label-history`: 3 requests, 1.25 s, 100.6 MiB peak RSS (6,228 bytes JSON; 21 versions).
- `get drug Abrysvo --section label-history`: 4 requests, 1.34 s, 102.0 MiB peak RSS (5,223 bytes JSON; 15 versions `SPL v15` back to `SPL v1`).
- `get drug Abrysvo --section label-history --label-section warnings_and_cautions --find "Guillain"`: 13 requests (9 zips), 5.68 s, 111.2 MiB peak RSS (3,481 bytes JSON; `SPL v11` published 2025-01-13 / label dated 2025-01-10, `before` `SPL v10` published 2024-12-23 / label dated 2024-12-19).
- `get drug Gintuit --section label-history`: 4 requests, 1.32 s, 102.2 MiB peak RSS (2,002 bytes JSON; 1 version `SPL v2`).
- `get drug Gintuit --section label-history --label-section warnings_and_cautions --find "Wound Infection"`: 5 requests (1 zip), 1.88 s, 107.9 MiB peak RSS (1,935 bytes JSON; `SPL v2` published 2012-04-18 / label dated 2012-03-20).
- `get drug Fluzone label-history`: 7 requests, 3.15 s, 104.2 MiB peak RSS (3,669 bytes JSON; 6 DailyMed label-set choices).
- `get drug Notarealbiomcpdrug label-history`: 7 requests, 2.12 s, 99.0 MiB peak RSS (1,206 bytes JSON; `absent`, citing DailyMed count 0).

Files changed:
- `crates/biomcp-types/src/drug/history.rs` (optional `published` and `revised` fields on `LabelVersion`) and regenerated schemas under `crates/biomcp-types/schemas/`
- `crates/biomcp-adapters/src/dailymed.rs`, `dailymed/{brand,history,packaging,spl,zip}.rs`, `openfda_label/dailymed.rs`, `sheet/{mod,preflight}.rs` (reusing shared ZIP preflight)
- `crates/biomcp-query/src/drug.rs`, `drug/dailymed_history.rs` (989 → 325 lines), `drug/dailymed_history/{find,list,read,reply}.rs`, `drug/drugsfda.rs`, `drug/drugsfda/{history,history_read,history_reply,history_search,history_search_tests,history_settle,label_text,lookup}.rs`, `drug/resolve/named.rs`
- `crates/biomcp/src/incomplete.rs`, `crates/biomcp/tests/ratchets/placement_allowlist.rs`, `sdlc/planning/architecture.md`
- `tests/cases/drug/label-history-dailymed.yaml`, `tests/cases/drug/label-history-dailymed-unread.yaml`, `tests/cases/drug/label-history-omitted-section.yaml`, `crates/biomcp/tests/runner/drug_names.jsonl`, and recorded replies under `tests/replies/drug/`
- `docs/reference/commands.md`, `site/src/data/help.json`, `site/src/content/docs/reference/commands/get-drug.md`
