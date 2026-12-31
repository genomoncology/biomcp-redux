# 1705 — The help shows how to ask for many at once

Status: OPEN.

Milestone: 1.1, last, because it describes the others
Reader: no, because it changes help texts; the examples run in docs-check.

## Outcome

An agent that asks about many drugs, trials or articles finds in the help how to ask for them together, and does it.

## Why

The same question about KRAS drugs, live with 1.0.3 on December 28, 2026, one run each:

| | Drugs named, of 108 checked by hand | Calls | Minutes | Text read |
| --- | --- | --- | --- | --- |
| The question alone | 68 | 147 | 5.9 | 864 KB |
| With nine lines on asking in batches | 96 | 47 | 4.9 | 729 KB |

The program can do it already. Nothing tells an agent. Both runs named all 18 drugs that are approved or in Phase 3, and all 15 phases in each table were right. In the second run many of the 96 stand in its lists of drugs that it couldn't settle.

The same lines help an agent without BioMCP as well. Asked with them on the same day, one run each: web search named 95 in 37 calls and 6.8 minutes, own scripts 99 in 15 calls and 6.1 minutes. With a source, and not only as unsettled, BioMCP named 54, web search 64, scripts 71. So this ticket brings BioMCP level in names and ahead in time, not more.

## Change

The tool descriptions, the help and the skill say, each in the place where an agent reads it before its first call:

- Trials of several drugs in one search: `query` with `AREA[InterventionSearch](NAME OR "CODE-NAME" OR …)`, about six drugs with their code names, 100 rows, `fields`.
- Trials of a target by `intervention`, which reads what is given in the trial, and not by `query`, which also finds every trial that only mentions it: 725 against 3,326 for KRAS.
- Articles for several drugs in one search: `(NAME[ti] OR NAME[ti]) AND TARGET`, `source` pubmed, `fields` pmid and header.title.
- Approvals for several applications in one `get`.
- The rest of a long reply: send the call in `next`.
- The largest `limit` where it isn't 100: trials take 100 rows; articles, FDA labels and companion tests 50. A smaller model asked each of the three for 100 and was refused.
- For lists, ask for the fewest `fields`: some apps cut a reply over about 20,000 characters in the middle (1687).

Short: the tool descriptions don't grow by more than 5 percent together. What it replaces goes.

**Since this was written** two calls came that do most of it: `search drug --target KRAS` gives the drugs of a target with all their names from NCI's Thesaurus (1684), and `search trial --intervention KRAS --drugs` the drugs of the trials found (1687); 1706 adds how far each is. So the first lines an agent reads name these, in this order, and the searches by hand above come after them. Measured on December 30, 2026, with the first two in the program: a smaller model called both, saw 92 drugs, and still listed 3 to 13 with a source, because it then asked for each drug by itself.

## Proof

- Each line is a call that a case sends as it stands.
- A smaller model is asked too, not only a strong one.
- The KRAS, KIT and MET question without any hint in the prompt, three runs each, before and after: calls, drugs named, wrong cells. A change of the help that doesn't lower the calls is taken back.
