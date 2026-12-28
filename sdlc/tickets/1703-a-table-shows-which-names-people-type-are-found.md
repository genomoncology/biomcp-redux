# 1703 — A table shows which names people type are found

Status: OPEN.

Milestone: 1.0.4 for the script and its first table; the mending of what it finds goes by its size

## Outcome

Before each release a table shows whether names that people really type are found at every source that takes them, against the source's own count.

## Why

Four faults of December 2026 have one root: a name is asked in one form, and each source does it in its own way. They were found one by one.

## Change

- A script with a fixed list of 60: brands, ingredients, salts, code names, biologics without their ending, two-drug names, genes with Greek letters and old names, variants by rs number and by protein change, everyday disease names.
- For each name and source: our total, the source's own total, and the reason when they differ. The source is asked slowly, one call at a time.
- It uses the installed program, so it needs no build. It runs before a release, not with each change.
- 1693 (trials by a drug's other names) joins it: one script, one table.

## Not in this ticket

One owner for all forms of a drug's name. Two exist today: `search_names` for trials, articles and side effects, and `with_aliases` for the exact-match lists. Joining them is the next step after 1.0.4, and this table is what makes it safe.

## Proof

With 1.0.3 the table shows the known faults: Coumadin, teclistamab, `sacubitril/valsartan`, rs113993960. With 1.0.4 those rows are right.
