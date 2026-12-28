# 1705 — The help shows how to ask for many at once

Status: OPEN.

Milestone: 1.0.4

## Outcome

An agent that asks about many drugs, trials or articles finds in the help how to ask for them together, and does it.

## Why

The same question about KRAS drugs, live with 1.0.3 on December 28, 2026, one run each:

| | Drugs named, of 111 checked by hand | Calls | Minutes | Text read |
| --- | --- | --- | --- | --- |
| The question alone | 69 | 147 | 5.9 | 864 KB |
| With nine lines on asking in batches | 88 | 47 | 4.9 | 729 KB |

The program can do it already. Nothing tells an agent. Both runs named all 18 drugs that are approved or in Phase 3, and all 15 phases in each table were right. In the second run many of the 88 stand in its lists of drugs that it couldn't settle.

The same lines help an agent without BioMCP as well. Asked with them on the same day, one run each: web search named 88 in 37 calls and 6.8 minutes, own scripts 91 in 15 calls and 6.1 minutes. With a source, and not only as unsettled, BioMCP named 42, web search 50, scripts 57. So this ticket brings BioMCP level in names and ahead in time, not more.

## Change

The tool descriptions, the help and the skill say, each in the place where an agent reads it before its first call:

- Trials of several drugs in one search: `query` with `AREA[InterventionSearch](NAME OR "CODE-NAME" OR …)`, about six drugs with their code names, 100 rows, `fields`.
- Trials of a target by `intervention`, which reads what is given in the trial, and not by `query`, which also finds every trial that only mentions it: 725 against 3,326 for KRAS.
- Articles for several drugs in one search: `(NAME[ti] OR NAME[ti]) AND TARGET`, `source` pubmed, `fields` pmid and header.title.
- Approvals for several applications in one `get`.
- The rest of a long reply: send the call in `next`.

Short: the tool descriptions don't grow by more than 5 percent together. What it replaces goes.

## Proof

- Each line is a call that a case sends as it stands.
- The KRAS, KIT and MET question without any hint in the prompt, three runs each, before and after: calls, drugs named, wrong cells. A change of the help that doesn't lower the calls is taken back.
