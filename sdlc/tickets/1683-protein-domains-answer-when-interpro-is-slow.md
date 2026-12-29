# 1683 — Protein domains answer when InterPro is slow

Status: COMPLETE.
Landed: 544dd5936aab4c3e7e7ae49df956080639401215

Milestone: 1.0.4

## Outcome

A question about a protein's domains gets its answer when InterPro is slow, and a person never waits without need.

## Why

InterPro has 8 seconds to answer (`crates/biomcp-adapters/src/interpro/mod.rs:19`). On December 27, 2026, about four in ten domain questions failed at that limit for twenty minutes. On December 28 seven of eight did. Asked directly, InterPro then took 9 to 32 seconds, or answered 503 after 15 to 31 seconds. With a limit of 45 seconds, five of six questions worked: 4 seconds, 25 and 32, and two came from the store.

## Change

- **Measure first.** At three times of day, 20 proteins each, asked one at a time: how long InterPro takes and how often it refuses. The limit follows from that, not from this ticket.
- InterPro declares its own longer deadline and command budget, as VAERS and Monarch do (0909 and 0912). No other source's limit changes.
- **A saved copy first.** If the store holds an older reply for the same question, the answer comes from it as soon as InterPro is slow, with its date, and is marked as today's fallback is. Find out why that didn't help on December 27: whether nothing was stored, or the fallback came too late.
- A question about several sections isn't held up by InterPro: the others come back as they do now.
- A 503 is reported as the source's refusal, with what to do next, not as our deadline.

## Not in this ticket

More requests at once to InterPro, a bulk copy of InterPro, and the limits of other sources.

## Proof

- The measurements, with date and time.
- A replayed reply that takes longer than 8 seconds is answered, on the command line, in local MCP and in hosted mode. Red before the change.
- A stored older reply is served when InterPro is slow, with its date.
- A question to `protein get` with several sections takes no longer than before when InterPro doesn't answer.
- What a calling app sees while it waits is written down: whether progress is sent, and that the hosted sign-in layer's own time limit is longer than this budget.

## Where this stands

- **What changes:** a question about domains alone gets its own InterPro limit, longer than InterPro's own queue, on the command line, in local MCP and in hosted mode. A stored older reply is served after a few seconds of waiting. A refusal is reported as InterPro's refusal.
- **What gets deleted:** nothing. The 8 seconds stay for `protein get` with several sections and for the health check.
- **What will prove it:** replayed slow replies on all three surfaces, a stored reply served while InterPro is slow, a `protein get` with several sections that waits no longer than today, and the measurements below.

Code this needed outside the InterPro adapter and `crates/biomcp-query/src/protein/`: four opt-in endpoint settings in `crates/biomcp-fetch/` (a short wait beside a stored copy, the statuses a source uses to refuse, a short wait for a turn, and what a 204 means) and the stored copy's notice in `crates/biomcp-query/src/status.rs`. Only InterPro uses them.

### Measurements

Each request is `GET /entry/interpro/protein/uniprot/ID/?page_size=25`, the one BioMCP sends, with curl, one at a time and two seconds apart, for the same 20 proteins. InterPro was unwell on December 27 and 28, 2026, so these are bad days.

| When (UTC) | Answered | Answer times in seconds | Refused | Refusal times in seconds |
|---|---|---|---|---|
| 2026-12-28 21:18 to 21:24 | 11 of 20 | 0.7, 0.7, 0.8, 4.3, 11.0, 11.5, 16.0, 20.9, 22.0, 27.5, 31.5 | 9 of 20: eight 503, one 404 | 503: 15.7 to 35.2; 404: 0.9 |
| 2026-12-28 23:25 to 23:27 | 18 of 20 | twelve from 0.6 to 3.4, then 6.0, 7.0, 7.0, 8.8, 10.3, 26.4 | 2 of 20: both 404 | 1.5, 14.4 |
| Third time of day | still to do | | | |

- The old 8 seconds were enough for 4 of 20 in the first round and 15 of 20 in the second. All 29 answers came within 32 seconds. The second round asked for the same proteins, so InterPro may have had some answers ready.
- **What the 503 says:** `Timed out waiting for a free Elasticsearch slot`. InterPro holds a request until a search slot is free, then answers or gives up by itself.
- **Asked again a few minutes later,** two of the five refused proteins were answered, after 15.7 and 10.5 seconds. Two got another 503, and one a 408 `Query timed out` after 36.7 seconds.
- **On a good day** InterPro takes about a second: the recordings of November 2026 show 0.4 to 2.7 seconds.

**The third round,** at another time of day, such as a weekday morning. It takes 1 to 8 minutes and prints one line for each protein: time, protein, HTTP status, seconds.

```bash
for id in P04637 P00533 P38398 P51587 P15056 P01116 P42336 P60484 P35222 P00519 P10721 P36888 O60674 P11362 P21802 P08581 Q9UM73 P04626 P07949 P40763; do echo "$(date -u +%FT%TZ) $id $(curl -s -o /dev/null -m 90 -A curl -H 'Accept: application/json' -H 'Accept-Encoding: identity' -w '%{http_code} %{time_total}' "https://www.ebi.ac.uk/interpro/api/entry/interpro/protein/uniprot/$id/?page_size=25")"; sleep 2; done
```

### The limit

A question about domains alone waits up to 45 seconds for InterPro, and its command up to 50. That is longer than every answer and refusal InterPro gave by itself (the slowest took 36.7 seconds). On a good day nobody waits longer than before.

**What it means for other callers:** a server that runs two calls at once can have one place held for up to 50 seconds, as VAERS can hold one for 60. It can't lose both to InterPro. BioMCP asks InterPro one question at a time, and a second one gives up after 5 seconds in line. It then answers from its stored copy, or says that InterPro is busy and to ask again in about half a minute. The rule for taking turns itself didn't change.

### Why the stored copy didn't help on December 27

Almost certainly nothing was stored for those proteins; this follows from how 1.0.3 behaves, not from the server's log, which I didn't read. In 1.0.3 a stored copy of a protein with up to 25 entries is served when the 8 seconds end, so a question with a stored copy would not have failed. The late answers were dropped, so they were never stored either. One real fault remained: for a protein with more than 25 entries (P27708 has 26), the first page used up all 8 seconds, so the stored second page was never read and the question failed.

Now a stored copy is served 3 seconds after InterPro is asked, or sooner when it refuses. The 3 seconds are for the whole answer, not for each page, and the optional count of signatures is then skipped. The reply is `partial`, the source is `stale`, and a notice gives the copy's date.

- The date is the oldest InterPro reply's own. An answer filtered by type used to get a new day of its own; now a new question reads the stored replies again, so nothing older than a day passes for current.
- `--offline` gives the date too. `--fresh` waits for InterPro's whole limit, then gives the stored copy with its date and says that InterPro gave no new reply.
- When a page is missing and InterPro is silent, the question fails and no stored copy is claimed.

### Found while measuring: a busy InterPro read as "no domains"

InterPro also refuses with HTTP 404 and the body `{"Error":1040}`, a database error. BioMCP 1.0.3 took that for "not found": it answered `absent` for P04626 (ERBB2), P07949 (RET) and Q9UM73 (ALK), and would keep that answer for 10 minutes in place of a stored copy. A protein that InterPro has nothing for gets a 204, never a 404. So 404 and 408 now count as refusals, like 503. A 204 is believed: it answers with no domains and replaces the stored copy.

### After a refusal

BioMCP never sleeps long for InterPro. After a refusal it asks once more only if InterPro asks for a wait (`Retry-After`) of at most 3 seconds, or names none; then it waits 1 second. Otherwise it answers at once: from the stored copy if there is one, else with the failure. Both pass on the wait that InterPro asked for. So two refused questions never sleep in both places of a small server. A 429 counts as a refusal here too. InterPro named no wait in our measurements.

- A 204 is a correct zero whatever its media type, and replaces the stored copy.
- `--fresh` keeps one second back for the stored copy only when at least 3 seconds are left for InterPro. With a shorter limit of the user's own, such as `source_timeout_seconds.interpro` at 1, InterPro is asked for the whole of it.
- Once one page came from the store, the others do too, without asking InterPro again.

### What a calling app sees while it waits

Nothing: BioMCP sends no progress messages over MCP. The hosted sign-in layer waits 270 seconds, well over the 50-second budget; that number is in the hosting setup's own settings, not in this repository. An app with its own shorter limit gives up first.

### Proof

- **Before,** with the released 1.0.3 and the same recordings: P36888 (answered after 10.5 seconds) fails with `deadline-exceeded` on the command line, in local MCP and in hosted mode. P10721 (refused after 15.7, then answered after 15.7) and P01116 (refused twice) fail the same way. P35222 (the 404) reads `absent`. The stored copy of P27708 fails.
- **After:** `tests/cases/protein/slow-domains.yaml` and `refused-domains.yaml` on all three surfaces, and these trials in `crates/biomcp/tests/runner/protein_domains/slow.rs`: `slow-stored-copy` (command line and hosted), `slow-stored-day` (the date with a filter, `--fresh` and `--offline`, and no claim when a page is missing), `slow-second-question` (a hosted server with two places still answers a third question), `slow-refused-places` (the same when InterPro refuses two questions and asks for 30 seconds), `slow-retry-after` (short waits are waited out, long ones passed on), `slow-refused-copy` (a stored copy passes the asked wait on), `slow-short-limit`, `slow-confirmed-nothing` and `slow-beside-other-sections`. `crates/biomcp-fetch/tests` covers one 3-second wait for two pages, a refusal that must not replace a stored copy, a 204 that must, and a failed fresh read.
- **Live,** on 2026-12-29 from 00:20 to 00:22 UTC, `protein domains` on this branch answered Q9UM73 (ALK) in 23.6 seconds, P35222 in 9.5 and P31749 in 15.2. All three are past the old limit, and 1.0.3 had called Q9UM73 `absent`.
- **Several sections:** with InterPro silent for 20 seconds, `get protein P00533 domains complexes interactions` stops waiting for it at the same 8 seconds, returns the other sections, and offers `protein domains P00533`, which waits longer.

### Assumed

- `get protein ID domains` for one protein is a question about domains alone and gets the long limit. With more sections or more proteins it keeps the 8 seconds.
- A refusal is asked once more, not twice as before. InterPro has sent us no 429.
- The count of member-database signatures is optional, so it waits at most 3 seconds.

### Left out after the review

- **A wrong "no domains" kept by 1.0.3** is still given for up to ten minutes after an upgrade, until it expires.
- **When a local server's places are all taken,** its advice on when to try again counts the ordinary time limit, not InterPro's longer one, so it can be too early. It isn't a one-line change.

### Checks, and what is left

On December 29, 2026, on build machines, with main at `4a0c418aec` merged in:

- **Passed on the final product code:** formatting, Clippy for the whole workspace, all 273 fetch tests, all 96 query tests, the ratchets, and 39 of 40 protein, domain and complex cases, `slow-domains.yaml` and `refused-domains.yaml` among them.
- **The 40th, `slow-short-limit`,** had a mistake of its own: its recorded answer took 15.7 seconds, not 0.7. With that corrected, all nine `slow-` trials and Clippy for the program and its tests pass. Nothing else changed after the full run.
- **Red before:** with the program of `5112016e17`, each of the five new or changed trials fails for its own reason: `slow-retry-after` (a 429 that asks for 1 second fails), `slow-refused-copy` (the asked wait is missing), `slow-refused-places` (no answer within 20 seconds), `slow-short-limit` (the stored copy, though InterPro answers in 0.7 seconds) and `slow-confirmed-nothing` (15 old domains after a 204).
- **A shared fault found earlier and fixed:** the short wait for a turn had changed what every source says when BioMCP's own pacing can't let a request start in time. `declared_burst_admits_only_its_capacity_and_expired_rate_waiters_leave` covers it.
- **Last run before the first review's points were fixed** (`865db44e31`), when they passed: the 8 structure checks, the 124 adapter tests and the docs check. The landing check runs them again.
- **A test that fails now and then without this change:** `a_streamed_part_check_stops_at_the_sync_time_limit` must end within 15 seconds of real time. With main's fetch code of `64297e88b3` it failed twice in six runs on a busy machine. It passed here. It needs its own fix.
- **Not done:** the third round of measurements, and `make handoff-check`.

## Merged with 1698, December 29, 2026

Both changed the shared request code; the two sets of lines stand beside each other. On the merged state the structure checks, all library tests of fetch and query, and every case about proteins, sources, status, retries, throttling and pathways pass. Five proteins asked live beside 1.0.3 give the same domains.
