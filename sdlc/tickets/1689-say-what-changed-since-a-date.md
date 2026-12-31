# 1689 — Say what changed since a date

Status: OPEN.

Milestone: after 1.1
Reader: yes, because a change left out would read as no change.

## Outcome

A person who made a table last month asks what has changed since, and gets the changes with date and source.

## Why

On September 1, 2026, FDA removed the colorectal use of adagrasib from its label. Every table made before that is wrong and doesn't show it.

## What is there already

`trial search` takes `updated_since`; `drug search` takes `approved_from`; `drug get` with `label-history` lists the versions of a label and can search them. What is missing is one way to ask for a list of drugs, and to see what changed in a trial's record.

## Change

- **Trials:** rows for a list of drugs or a target since a date, with what the registry itself dates: first posted, last updated, results posted. The registry's interface gives today's record, not the older one. So "updated" is said, never what was changed, unless a documented source for the history is found. Look for one first.
- **Approvals** since a date for a list of drugs, from FDA's record.
- **Labels:** which of the drugs got a new version since the date, and for the sections on use, the sentences that came or went, word for word with both versions' links.
- A recipe in help that asks these three together.

## Not in this ticket

Watching by itself, mails, news.

## Proof

- Adagrasib since August 1, 2026: the removed colorectal use, with the date and both label versions.
- A drug without any change says so, and which sources were asked.
- A source that doesn't answer is named; the others stand.
