# 1714 — A CAR-T's label history comes from DailyMed

Status: OPEN.

Reason: Landed without its code on December 30: the branch had not been pushed
Landed: b14365f6d63a95bc7373f782449c9f62f50e8469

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
