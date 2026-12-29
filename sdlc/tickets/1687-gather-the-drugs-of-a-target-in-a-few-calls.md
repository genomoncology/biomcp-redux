# 1687 — Gather the drugs of a target in a few calls

Status: COMPLETE.
Landed: 837281ee41e0217bc953af806d2f401a5368a6a2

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

## Where this stands

- **What changes.** `search trial --intervention KRAS --drugs`, and `drugs` in the typed trial tool, answer with the drugs of all matched trials instead of the trials.
- **What gets deleted.** The site count's own paging loop. It moves to `ctgov/every_page.rs`, and both lists use it.
- **What will prove it.** The cases `trial/drugs*.yaml` and the typed case beside them, refused by 1.0.0 as an unknown option, and the measured lists for KRAS, KIT and MET.

**How it answers.** One request per 1,000 trials, with the ten fields the list needs, and none after the registry's total is reached. `ctgov/drugs.rs` keeps for each name the statement of one trial and a count, never a trial.

**Words.** After the outside review of the first version the rule was turned round. `ctgov/drug_words/` no longer looks for a target and then for reasons against it. It reads a statement word by word from closed lists, and a word on none of them ends the reading without words:

- The drug's own name and then a statement: "X is a T inhibitor", "X, a T inhibitor", "X (T inhibitor)", "X targets T"; or "T inhibitor X"; or the opening of the drug's own description, if it names no other intervention of the trial and says nothing of a second drug: "PD-1 antibody is given on day 1, and GM-CSF on days 1 to 7" is a statement about neither.
- Only the registered name is the drug's own name. Another name never counts, because trials register a partner there: EVER4010001 has the other name Pembrolizumab. This costs about 15 of 500 rows their words.
- Nothing from a sentence with prior, previous, after, progression, failure, resistant, naive, treated, exclusion, washout, "or" and their like.
- Nothing if the text goes on in a way that could take the statement back: "ALK inhibitor-treated", "inhibits MET signaling".
- Nothing for a row that names several drugs (also with ";") or an arm, or whose name is itself a target or a class.
- "ALK-5", "ACE-2", "HLA-A2" and "VEGFR2" are other genes, and a "VEGF receptor inhibitor" acts on the receptor.
- A target or a class ("KRAS G12C", "ACE inhibitor") is not listed under `other_names`.

**Order.** First the drugs with such words, then drugs whose own name says that they are against the target, without words, then the rest by number of trials. The name has to hold the target as a word and tie it to a drug: "KRAS peptide vaccine", "anti-EGFR CAR-T", "T cells targeting KRAS G12D". The word alone is not enough. Over the 14 lists below it would have put about 30 allergy products of the maker ALK first for ALK, some 40 metformin and other rows for MET, 26 test and dosing kits for KIT, and "BRAF V600E positivity" for BRAF. With the rest stay:

- a placebo, a control, a comparator, a test, an assay, a blood sample, an imaging agent;
- a name that some trial registers as something other than a drug, or that trials give only in comparator arms;
- a name that holds several drugs, or is a phrase ("... from anti-PD-1 therapy", "PD-1 antibody-activated cells").

A comma, a semicolon or an "and" in a name joins a second drug, unless what follows is

- a description: "Autologous, engineered T Cells targeting KRAS G12D";
- a statement about the drug before it, which is a trial code or is followed by "a" or "an": "ARRY-334543, EGFR/ErbB2 inhibitor", "HLX10, an engineered anti-PD-1 antibody". "Anlotinib, PD-1 inhibitor" names two drugs;
- a form: "; oral";
- another target in one list of targets: "CD19 and CD22 targeted CAR-T cells", "targeting PD-1 and VEGF". "SOX and PD-1 antibody" names two drugs.

This is for the order only. A name with such a mark still gets no words. Over the saved trials of 22 targets it moved 32 names up, each read by eye and each one drug, and none down.

**What I decided.**

- The target is sent as typed. A drug list skips the lookup of other drug names, because MET and KIT are not names of drugs.
- The next call carries `next_page`, for instance `135-8c5f1173`: the row it starts at and a mark of all names in their order. A list that has changed since is refused with the call that starts again. That can happen within the store's day, because each registry page is stored and expires for itself. A bare `--offset` is refused, because it knows no list.
- While trials are missing, the reply shows the start of what it has and says "1,629 of 2,628 trials not read; ask again from the start". `next` is the same call, which reads on from the stored pages.
- `--limit` is refused, also `--limit 10`, because the pages are cut by size. So are `--source nci`, `--count-only`, `--site-count` and `--arms-for`. The corrected call leaves out all of them at once, also for `--site-count` with `--count-only`, which clash with each other too. All other filters combine.
- The registry's types drug, biological, genetic, combination product and dietary supplement count as drugs. The reply gives the number of other names, such as biopsies. No drug of the KRAS key is among them.
- The drug list is an addition to `biomcp.trial-page/21`. Its fields are optional, nothing 1.0.0 had is gone or narrower, and a reply without `--drugs` is as before. A program written for 1.0.0 gets a drug list only by asking for it, and then sees no `items` and a field `drugs` it doesn't know. The first versions raised the number to 22 by hand, without need, and `make compatibility-check` refused that.
- The page line is the first field of the result. In JSON the reply's own head comes before it: schema, status, query and page. In the text form it is the first line.

**Measured on December 29, 2026,** on an older laptop-class processor with a development build. The program alone takes about 70 MB.

| Target | Trials read | Requests | Names | Pages | First call | Later page | Peak memory |
| --- | --- | --- | --- | --- | --- | --- | --- |
| KRAS | 718 | 1 | 812 | 6 | 1.5 s | 0.8 s | 100 MB |
| KIT | 2,629 | 3 | 860 | 7 | 3.3 s | 1.0 s | 109 MB |
| MET | 9,563 | 10 | 3,943 | 29 | 10.6 to 12.6 s | 6 s | 107 MB |
| SOS1 | 6 | 1 | 6 | 1 | 1.3 s | | 98 MB |
| a name no trial has | 0 | 1 | 0 | | | | |

MET's times and SOS1 are from the first version. Each call also asks for the registry's version once. Later pages come from the cache.

**Every row with words and every row placed by its name, read by eye,** before those 32 names, in the program's replies over the trials of that day. "Wrong" counts rows that only the trial's own statement makes wrong; there is no other wrong row.

| Target | Rows with words | Wrong | Rows by name | Wrong |
| --- | --- | --- | --- | --- |
| PD-1 | 97 | 1 | 87 | 0 |
| PD-L1 | 42 | 2 | 39 | 0 |
| HLA | 0 | | 0 | |
| HPV | 5 | 0 | 26 | 0 |
| FGFR4 | 4 | 0 | 1 | 0 |
| CTLA4 | 26 | 1 | 14 | 0 |
| VEGF | 23 | 0 | 25 | 0 |
| KRAS | 26 | 0 | 14 | 0 |
| EGFR | 45 | 0 | 27 | 0 |
| HER2 | 36 | 0 | 27 | 0 |
| KIT | 12 | 0 | 1 | 0 |
| MET | 21 | 0 | 4 | 0 |
| ALK | 16 | 0 | 1 | 0 |
| ACE | 7 | 1 | 3 | 0 |
| RET | 3 | 0 | 1 | 0 |
| ROS1 | 7 | 0 | 1 | 0 |
| BTK | 12 | 0 | 2 | 0 |
| BRAF | 8 | 0 | 4 | 0 |
| DPP4 | 8 | 0 | 5 | 0 |
| CAT and REST, names that are words | 0 | | 0 | |

The saved trials of the first seven targets and KRAS hold the arms. Those of the others were saved without them, so there the rule on comparator arms had nothing to work on.

- **The trials' own mistakes.** The program quotes the trial faithfully and can't know better from the text:
  - losartan, "ACE inhibitor" (NCT05132712);
  - pembrolizumab (NCT04754815) and tislelizumab (NCT06598527), "PD-L1 inhibitor";
  - AGEN1884, which is an antibody against CTLA-4, "Anti-PD-1 Antibody" (NCT04430036);
  - abatacept, "Targeting CTLA-4" (NCT03440892).
- **Walks.** For 14 of these targets every page was read by the program's own next calls: no name missing, none twice. The longest reply was 17,520 characters.
- **Recovery, live.** KIT with an empty cache and a limit of two seconds: 629 of 2,629 trials missing and a restart offered; the restarted walk gave 860 names, each once.
- **KRAS key.** 84 of its 108 scored drugs are in the list, as before. 33 are on the first page. It was 39 with the first version's 65 rows with words, 27 before names counted for the order, and 31 before a comma could be followed by a description.
- The typed tools' descriptions grow by 0.12 percent, from 99,023 to 99,138 characters.

**Not good yet.**

- The registry reads MET broadly: 9,563 trials match, among them trials of metformin, so that list has 29 pages. A condition or phase filter shortens it.
- The strict sentence rule also drops good words: "BBO-11818, a pan-KRAS inhibitor, in subjects with locally advanced unresectable or metastatic" tumours, because of the "or".
- The measure for the release, three runs against web search and own scripts, is not done. It needs model runs.

**Checked on December 29, 2026,** on the final code with main merged in. All pass: the cases of `trial`, `mcp`, `help`, `next` and `search/fields`; the tests of the libraries and of the program; the structure checks, clippy and the format check; the generated pages; both scans. On the first reviewed version the first new cases fail: nine rows carry words they shouldn't, a partial list calls itself "last page", `--limit 10` and a bare offset are accepted, and `--source nci --limit 20` gets only help. On the second reviewed version the case for targets given in combination fails, with words for six rows that should have none and six rows wrongly placed by name, and `--site-count --count-only` gets only help.
