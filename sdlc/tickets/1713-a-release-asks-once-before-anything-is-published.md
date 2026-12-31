# 1713 — A release asks once before anything is published

Status: OPEN.

Milestone: 1.1

## Problem

Since December 29, 2026 the environments `pypi` and `release-publication` of `genomoncology/biomcp` name Ian as required reviewer. The publication jobs of `release.yml` start in stages and each stage asks: GitHub and the container, then PyPI and Homebrew, then the MCP Registry, then the `latest` marks. That is three to five approvals within about ten minutes, and between the first and the last a release is half out.

## Wanted

One approval per release, before anything is published. After it the whole publication runs through.

The protection must not get weaker. The trap: a first job that asks, with the other jobs only `needs`-ing it, protects nothing by itself, because the workflow comes from the tagged commit, and whoever can set a tag can remove that job. So no credential may be reachable without the approval:

- PyPI's trusted publisher accepts only an environment that asks.
- The Homebrew key lies only in an environment that asks, not in the repository's secrets, where any workflow can read it today.
- The container, the release and the registry use the run's own token; say in the ticket what guards them.

One way to look at first: a single publication job in the one environment that asks, with the channels as its steps in today's order. Compare it with other ways and pick the simplest that keeps the list above.

## Proof

- A rehearsal in the development repository with a reviewer set there: exactly one question, nothing published before it, everything after it.
- A rejected approval publishes nothing.
- A failure in one channel can be repeated without publishing another twice.
- A test that fails when a publication step is reachable without the environment that asks.
- `docs/development.md` and the comment at the top of `release.yml` say what happens.

For 1.1. The settings at GitHub and PyPI change only with Ian's yes.

## Settled on December 30, 2026

- **One job,** `publish`, in the environment `release-publication`, with the channels as steps in today's order. PyPI's trusted publisher moves to that environment.
- Its summary says in plain words, before the approval, what one approval publishes: the five places, and `latest` too. The website isn't part of it.
- Install checks and `publish-latest` follow in the same run without another approval, `publish-latest` only when every check is green.
- Each step first looks whether its part is already out. The same content: it goes on. Other content: it stops. The image does this today; the other four need it.
- **The check of a package index waits** up to ten minutes for the new version and says how long it waited. In 1.0.3 and 1.0.4 `biomcp-python` failed because PyPI's list was a minute late. A version that is there and wrong fails at once.
- The proof that counts most is a rehearsal that stops half-way and goes on without publishing twice.

## The rehearsal and the install script (was 1696)

- On a dispatch with `rehearsal=true`, an install script that differs from the one biomcp.org serves is a warning in the run's summary, with both SHA-256 sums and the sentence that the website must serve this file before the tag. A site that can't be reached is told apart from a difference and warns too.
- On a tag push nothing changes: a difference stops the release before any channel publishes. The contract test (`release/test_workflow_contracts.py`) fails if the tag path only warns.
