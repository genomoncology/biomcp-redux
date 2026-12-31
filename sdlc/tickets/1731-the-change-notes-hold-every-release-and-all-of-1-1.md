# 1731 — The change notes hold every release and all of 1.1

Status: COMPLETE.
Landed: 8f0e922c72fcb0fa4c1af704fa9db81240228250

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

## Where this stands

- **Texts.** Section 1.0.4 is word for word that of `release/1.0.x`, and everything below it is the same too. Section 1.1.0 is new. `release/notes.md` opens with 1.1 and keeps the part on 1.0 and on moving from 0.9, which the upgrade guide and `scripts/check_docs.py` use. The decision says what is in 1.1 and what comes later.
- **The check** is `noted_releases` in `release/workflow.py`. It runs in the step `identity` of the release workflow's first job, for a tag and for a rehearsal, and in the cold rehearsal (`release/rehearse.py`). It doesn't run at a landing.
- **Its list** is the version tags of the public repository from 1.0.0 on, read with `git ls-remote`, because the job fetches the full history without tags. So `release.yml` didn't change, and a rehearsal in the development repository, which has no release tags, reads the same list. If the tags can't be read, or none come back, the release stops.
- **Proof.** Before the texts, the check named 1.0.4 against the real tags. The tests in `release/test_workflow.py` failed before the check and passed after it.
- **Options.** Compared by a program, main's reference has five options that 1.0.4 lacks: `--target`, `--novel-drugs` and `--next-page` for `search drug`, `--drugs` and `--drug-stages` for `search trial`. All five and the source `ncit` are in the section.
- **Left out.** Tickets 1714 and 1720 were marked as landed on December 30, 2026 without their code. Their entries follow once the code is on main and has been tried.
- **Not changed.** `sdlc/plan.md` still sums up 1.1 as datasets, documents and saved work for hosted accounts.
