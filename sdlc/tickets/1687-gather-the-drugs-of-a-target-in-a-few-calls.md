# 1687 — Gather the drugs of a target in a few calls

Status: OPEN.

Milestone: 1.1

## Outcome

One call lists the distinct drugs in the trials of a target, each once, small enough that an agent can read all of them.

## Why

On December 28, 2026 the question "which drugs act on KRAS" was asked with BioMCP (147 calls, 68 of 108 hand-checked drugs named), with web search (70) and with scripts of the agent's own (84, 23 calls). An outside reading of the logs showed:

- Our trial replies already held 87 of the 111 names on the list as it was then. The agent lost 18 of them in 864 KB of text.
- The script read 513 trials, kept their distinct drugs, and showed the model one line for each.
- With hints on asking in batches, BioMCP named 88 in 47 calls (1705). What is left is text: 729 KB, of which about 380 KB were lists of trials, read only to find names. Each trial shows its first three drugs only, so a drug listed fourth is missed.

## Change

- For a target and its mutations, asked together: all trials whose interventions name it, all pages, every intervention, not the first three. For KRAS that is 725 trials in one page of the registry and 804 names; as short rows 51 KB. A list from every trial that only mentions the target would be 3,337 trials and too large for a reply (150,000 characters).
- One row per name: the name, the other names that the trial states, how many trials, one trial ID with its link. Partners such as cetuximab are in it; the program doesn't decide what acts on the target.
- If the trial itself ties the drug to the target, its own words stand in the row, at most 120 characters, taken first from the drug's description, then the title, then the summary: "SY-5933: KRAS p.G12C inhibitor". They come without being asked for: of 46 drugs left unsettled in a measured run, the agent had asked about nine. Words about the patients' mutation are not words about the drug ("in KRAS-mutated cancers").
- A page of the reply is at most 18,000 characters, because some apps cut a longer one in the middle without the model being able to read on. Measured on December 28, 2026 with a smaller model in the Pi app: replies of 27,000 to 32,000 characters arrived as 20,600, with about 70 of 100 trials. So the whole KRAS list, 51 KB, never goes out as one reply.
- A page of several says so in the first words of the reply, so that a weak model can't miss it: "page 1 of 3, 100 of 260 drugs; next call: …". The same for 1684's list.
- Drugs that a trial's own words tie to the target come first, then the others by number of trials, so that a model that stops after one page has the best part.
- The reply says how many trials it read, what it left out and how to go on.
- Names that a trial states as "other names" are shown as that trial's statement. They join two drugs only as 1684 says.
- The paging in ctgov/site_count.rs reads 1,000 projected rows at a time and checks for repeats; take that loop, not the search with 100 rows.

Beside it: 1705 the help, 1684 target to drugs from NCI, 1706 how far many drugs are.

## Not in this ticket

Charts, ranking, advice. Judging which drug acts on the target.

## Proof

- KRAS with its mutations: how many of the 111 are in the list (88 in a trial of the design), time, size, requests, peak memory.
- The same for KIT and MET.
- The measure for the release, on the middle run of three, for KRAS and one lesser-known target, against web search and own scripts with the same question: more drugs named than the better of the two, at most 40 calls, faster than both, not dearer than web search, every cell with a link, no wrong cell. Drugs named with a source and drugs named as not settled are counted apart. It is reported as it comes out, missed or not.
