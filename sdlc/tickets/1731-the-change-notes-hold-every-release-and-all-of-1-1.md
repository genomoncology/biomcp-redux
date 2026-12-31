# 1731 — The change notes hold every release and all of 1.1

Status: OPEN.

Milestone: 1.1

## Outcome

The change notes on main tell a reader everything that changed in every release, and a release can't go out without them.

## Problem

`CHANGELOG.md` on main goes from 1.1.0 straight to 1.0.3. The section of 1.0.4, released on December 30, 2026, stands only on `release/1.0.x`. The section of 1.1.0 has three entries and leaves out most of what is new, such as `search trial --drug-stages`, `search drug --target`, `--source ncit`, `--novel-drugs`, two-drug searches and `--limit` on lists of drugs. `release/notes.md` still has the title 1.0. The release check (`release/workflow.py`) reads only the top heading and its date.

## Change

- The section of 1.0.4 comes over word for word from `release/1.0.x`.
- The section of 1.1.0 says what a user can do now that they couldn't, what gives another answer than before and what to change in a program, from the commits since the branch point. A thing that isn't released yet and was repaired before the release isn't a correction.
- `release/notes.md` is the text for 1.1.
- The release check stops when a released version has no section: the version tags are the list, not one kept by hand. It names the missing one.
- `sdlc/decisions/what-comes-in-1-1.md` still promises datasets, documents and cloud storage. It says what is in 1.1 and what comes later.

## Proof

- The check fails on today's file and names 1.0.4, and passes on the new one.
- Every option that the help of main has and the help of 1.0.4 doesn't is named in the section of 1.1.0. Compared by a program once, not kept.
