# 1682 — A call with one possible meaning is answered

Status: COMPLETE.
Landed: 92f387aef8d3ca2c6cd9817b697c378827563c13

Milestone: 1.0.4

## Outcome

Where a tool call can mean only one thing, BioMCP does it and says in the answer how it read the call. Where it can mean two things, it refuses as today, with a corrected call that is ready to send.

## Why

In 54 refused calls that agents made in our own chats in December 2026, the largest group, 19, left out `action` or put it in the wrong place: `{"search": {"condition": "melanoma"}}`. The call names `search`, and nothing else is possible. An agent usually recovers, but the person waits, and some agents give up.

## Change

These are readings of the call before it is checked, in the typed tools (`crates/biomcp/src/mcp/typed`). One owner holds them, as data where it can.

- **The action.** Missing, with exactly one action's object given: that action. The same for `{"action": {"search": {…}}}`. Options beside the action instead of inside its object: move them in. No action and no object: the action whose options hold every name given, if there is exactly one.
- **The option's name.** A second name for the same thing, per action: `drug` for `intervention` in a trial search; `symbol` for `id` in `gene get`; `sections` for `section`; the plural of a name that takes a list, such as `conditions`. For the protein actions, `id` for `accession` and for `isoform`, and `gene` when it leads to exactly one reviewed human accession. If both names are given with different values: refuse.
- **The value.** `Phase 3` and `Phase III` as `3`. Two statuses in one trial search as either of them, if the source can ask it in one search; the total must count both. `state` and `city` in a trial search only if ClinicalTrials.gov can filter by them in the same request; if it can't, they stay refused, and the ticket's record says so.
- **A source or section that only one choice fits.** `disease get` with `section: genes` reads Monarch without `source`, because no other source has that section. `drug get` with `section: targets` has two sources, so it stays a refusal.
- **What the answer says.** One notice with the call as it was read, in the form that would have been right. A call that needed no reading carries none.

## Not in this ticket

The command line. Guessing at misspellings. Any value that would change what is searched, such as `open` for a status: it could mean recruiting, or recruiting and not yet recruiting. New options.

## Proof

- Each reading has a case that is red before the change: the call as an agent wrote it gives the same `result` as the right call, plus the notice.
- For each reading, a neighbour with two meanings is still refused, and the call in its `next` works as it stands.
- The 54 refused calls, replayed: how many now work, how many are still refused and why, and none of them answers another question than the one asked. A second reader checks that last point.
- A right call's reply is byte for byte what it was.
- The tool definitions don't grow by more than 1 percent.

## Where this stands

Built, reviewed twice, and reworked after each review.

- **What changes.** A typed call first goes the ordinary way, with the checks that run before a source is read. Only when it is refused there does `crates/biomcp/src/mcp/typed/reading.rs` read it and hand the ordinary path the call in its right form. The reply then carries `read_as`: that call's `name` and `arguments`. A call that fits two readings is refused, and `next` holds each of them as a call that was checked first.
- **What gets deleted.** Nothing a caller sees. The refusal code stops building a help step where a corrected call exists.

**The outside review** rejected the first version at `1c425e691b` with ten points. Three rules answer most of them, and hold for every reading:

| Rule | What the review had found |
| --- | --- |
| A call that worked before is never touched | A trial search with `phase: PHASE3` and `fields` lost its columns |
| A reading that would drop, overwrite or choose between anything the caller sent is no reading | `id: BRAF` with `input: KRAS` answered one of them; the gene `ALL` became "all sections"; `text` beside an article search was dropped; `state: open` searched for a place; two sources beside a GTR number were replaced by GTR |
| What the reply offers has been checked like a real call, and carries every filter | One of two offered trial searches had lost `status`; a refusal showed a `read_as` that was itself refused |

The other two points:

- An unfinished protein lookup keeps its own reply, which names the source that failed, instead of offering the one protein it did find.
- The change in `trial/drug_names.rs` stays, in a commit of its own. A query such as `AREA[InterventionSearch](KRAS OR "pan-RAS") AND AREA[Phase]PHASE3` was looked up as a drug name, and the reply called it a combination stated by MyChem.info. A registry expression isn't a drug name, so nothing is looked up. The case is `trial-search/trial/registry-expression`.

The rules took some readings back: a city or state beside a facility or a point on the map, a state outside the United States, Puerto Rico, and two statuses or a place beside `query`, which the first version put into `keyword`. One was added: a name in `fields` that ends just one path of the rows, such as an article's `title`.

**The second review**, 126 calls on `d008796c86`, found three more. A look for others of the same kind found those in the last column.

| What it found | Now | Of the same kind |
| --- | --- | --- |
| `state: Washington` answered with a site in Perth, Australia | A state is read only together with the United States, on one site, and `read_as` shows both. With another country it is refused. | Puerto Rico as a state of the United States always gave nothing, because the registry lists it as a country. It is refused. |
| `section: null` decided between two meanings of `status` | An option sent as `null`, an empty text or an empty list counts as not sent before anything is decided, so this call is refused with both calls offered. A call that worked in 1.0.3 is still not touched. | An empty list decided the same way and hid the only drug, source or place in five other shapes. An empty object, `{"search":{}}` beside an `id`, was refused without the two calls it could mean. |
| `protein features` for XIST, a gene without a protein, was answered as `protein get` | A lookup that settles no protein answers nothing else. `not_read` holds the call that was not read, with its position and limit, and the reason. Nothing found is a refusal; no answer from a source is a failure that names the source. | A half-finished lookup (CDKN2A with one protein unread) also became `protein get`, and offered its next calls. It now offers the call that was asked for, for each protein it knows of. |

**The lasting test** is `a_changed_call_keeps_its_meaning_or_is_refused` in `reading_tests.rs`. It takes every typed call in the recorded cases and every example call of the help, doubles, misplaces or renames one option, and accepts only the same meaning or a refusal. It adds a placeholder in five places, which must change nothing, and puts a gene whose lookup fails where a protein belongs, which must leave the call unread. The review's own calls are in the test beside it, and the refused calls agents really made in a third.

**Files outside `mcp/typed`.** `mcp/research.rs` (a gene becomes an accession while the call runs, and `read_as` or `not_read` is added), `command.rs` (the checks before a source is read, callable by themselves), `fields.rs`, `fields/select.rs` and `fields/rows.rs` (the one path a name ends), `biomcp-types/src/query/` with `biomcp-query/src/trial/drug_names.rs` (the registry expression), the structure check's lists in `crates/biomcp/tests/ratchets/` with `sdlc/planning/architecture.md` (the lasting test's file, listed with its reason), and `sdlc/public-scan-accepted.tsv` (ClinicalTrials.gov page markers in recorded replies).

**Red, then green.** `cargo test -p biomcp --test cases -- meaning` sends one table of calls, 25 read, 21 refused and 3 whose lookup settles no protein, through the built server on recorded replies. Each read call gives the reply of the right call, each neighbour with two meanings is refused with a `next` that runs, and each unsettled lookup says which call was not read. When the table held 22 read calls, `main` refused all 22, and 7 of the 15 refusals differed there. One older test, `mcp-parity/typed-followups`, expected a refusal for two shapes this ticket reads, `{"get":{"input":["BRAF"]}}` and `{"action":"get","input":["BRAF"]}`. It now expects the reading, and its other refusals are unchanged.

**Checked after the second review**, with `main` merged:

- Formatting, Clippy, the structure check, the unit tests of the changed modules, and the lasting test with the three beside it pass.
- All 523 cases of typed calls, hosted calls, saved work, chosen fields, trials and proteins pass on the final code.
- An earlier run of them found two faults, mended since. `"search": []`, a list in place of the action's whole object, was read as a search of every trial; it is refused again. A half-finished lookup kept the status `partial` though it answers nothing; it is now `failed`.
- Two cases that read a PDF, `mcp/typed/diagnostic-get.yaml` and `pdf-waits-for-a-short-read`, failed now and then on a busy machine, because the read stopped at its time or memory limit. Alone they pass three times out of three. This ticket doesn't touch PDFs.
- The structure check had failed on this branch, because the lasting test's file was in none of its lists. It is listed with its reason.

The case `two-meanings-are-refused` sends at most four calls to one server, because one server with all of them ran past the 60 seconds a case allows on a busy machine.

**The 54 refused calls**, sent live, one at a time, to the first version's build:

| Now | Calls | Which |
| --- | --- | --- |
| Read, and answered | 19 | 16 without their action or with it in the wrong place, some of them with a second name too; `symbol` and `symbols` for a gene's `id`; a disease's genes with the ID's own ontology |
| Read, but the source ran out of time | 1 | a genetic test by its GTR number; the right call runs out of time too |
| Refused as before | 27 | `fields` that name no row field, or on a call that has no rows (8); several variant IDs in one call (2); genome positions without a build (2); an rs number with several alleles (2); an NCI search by disease name (2); companion tests by drug (2); two that name a `source` that can't serve them; a variant that must be written another way, an HP ID with `ontology: mondo`, `drug get` targets, `ontology` without a source, a gene's `section_limit`, a three-source article search and an empty `help` (1 each) |
| Not refused by 1.0.3 either | 7 | three disease gene lookups, two command-line calls, two NCI keyword searches that need a key |

Sent again to the reworked build, without the network: the same 20 are read, so the rules cost none of them. After the second review all 54 get the same reading or refusal once more. Three of the 27 were read and then refused in the first version; they now get the plain refusal.

The 20 calls were also sent in their right form to `main`: each whole reply is the same but for `read_as`.

A second reader went through all 54 replies of the first version without seeing the code. They found no call read as another call. They named three answers that are wrong all the same. `main` gives the same ones to the right calls, and `sdlc/ideas.md` already holds both faults:

- `gene get` with `CT-BP` answers TBP, and with `C-ISK` answers KCNE1 (one call).
- A trial search with `exact_condition` for "multiple myeloma" counts 561 trials at `offset` 0 and none at `offset` 1 (two calls).

**Right calls.** With the first version, 170 right calls from the repository's own cases, each sent to `main` and to this branch on the same recordings: the same replies, but for the random IDs and clock times each server makes. The tool list is the same size (99,068 bytes) and the calls take as long.

**Assumed.**

- Statuses may also come as one text with commas. All must be the registry's own words.
- `gene` in `protein get` is read as `id`, which takes a gene.
- A GTR number names its own source, `gtr`.
- A name in `fields` that isn't spelled as the rows spell it stays refused, such as `phase` for a trial's `phases`.
- `read_as` and `not_read` are added by the MCP server only. The published reply schemas don't list them.
- `help {}` stays refused: nothing in it says what help was wanted.

**Not done.** `disease get` for an HP ID with `ontology: mondo` still suggests a call that is refused once more before `phenotype get` is offered, as 1.0.3 does. The check sits in the code the command line shares. Many of the older refusals suggest only help, where the same call without the refused option would work.

## What ClinicalTrials.gov can filter

Asked on December 28, 2026 with `query.cond=melanoma`, one request each, reading `totalCount`.

| Asked | Trials |
| --- | --- |
| `RECRUITING` / `NOT_YET_RECRUITING` / either, as `AREA[OverallStatus](RECRUITING OR NOT_YET_RECRUITING)` | 480 / 97 / 577 |
| `AREA[LocationState]` with `Ohio` / `OH` | 361 / 361 |
| `SEARCH[Location]` with the state `Washington`, any condition: alone / with the country `United States` | 17,280 / 17,254 |
| The same with `Puerto Rico`: as a state / as a state with `United States` / as a country | 127 / 0 / 3,105 |
| `AREA[LocationState]` with `District of Columbia` / `DC` | 94 / 94 |
| `AREA[LocationCity]` with `Cleveland` / `cleveland` | 165 / 165 |
| `AREA[LocationCity]` with `New York` / `New York City` / `York` | 500 / 500 / 14 |
| `SEARCH[Location](AREA[LocationCity]"Cleveland" AND AREA[LocationState]"Ohio")`, one site in both | 164 |
| `AREA[LocationCity]"Boston, MA"` | 0 |

So a state, a city and two statuses each filter in the same request as the condition, and the total counts them. The registry matches whole names, in any letter case, and knows the state codes. `query` already carries such a filter, so the right form needs no new option. `SEARCH[Location]` holds the state, the city, the country and the facility to one site. A city written with its state in one text finds nothing there, so it stays refused instead of answering "none".

## Merged with main, December 29, 2026

On the merged state (with 1698) the structure checks, all library tests of fetch and query, and every case about MCP, typed calls, trials, proteins and fields pass, 717 in all. The calls of both reviews give the same readings and refusals as before the merge.
