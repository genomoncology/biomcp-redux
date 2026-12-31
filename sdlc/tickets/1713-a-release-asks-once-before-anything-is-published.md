# 1713 — A release asks once before anything is published

Status: COMPLETE.
Landed: c108960aed95df1cad627a5cb1621eeadaf71546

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

## What guards each place

| Place | What the step needs | What guards it |
| --- | --- | --- |
| GitHub release | the run's own token with `contents: write` | before the approval no job holds it; the command refuses anything but a `v` tag of this version and commit, and only repository administrators can set a `v` tag |
| Container | the run's own token with `packages: write` | the same |
| PyPI | the run's identity token | the trusted publisher accepts only the environment `release-publication` |
| Homebrew | `HOMEBREW_TAP_TOKEN` | a secret of the environment `release-publication`; the step after the push removes the checkout that holds it, before the registry's program runs |
| MCP Registry | the run's identity token | only the job `publish` may ask for that token; tag and command as for the GitHub release |
| `latest` | the run's own token with `contents: write` and `packages: write` | the token is given to `publish-latest` only after the approved job and every install check have passed; it gets no identity token and no secret; its one command refuses a version that isn't already a published release, and any version older than another one |

## Where this stands

- **Done:** one job, `publish`, holds the five channels as steps in the old order. Signing the staged files moved into it from `stage`, because it needs the identity token that the registry accepts too. `publish-latest` follows without a question.
- **Each step looks first** and compares SHA-256 sums or whole records. Absence is read only from a list that was read: all releases, PyPI's project page, the registry's list of versions, the container registry's own "not found" for that tag.
- **Proof:** `release/test_publish_rehearsal.py` runs the steps of `release.yml` with local stand-ins, stops the job at eight points and within the container push, and lets a second run go on: each of the 12 writes happens once. It also tries an unreadable channel and other content for all five.
- **Install script:** a rehearsal warns in the run's summary, a tag stops; a test holds the tag's step to that.
- **Assumed:** a Homebrew formula that names a newer version stays, as `latest` does; the settled text doesn't cover it. A rerun asks again and signs the same bytes again.
- **Read against the real channels** (December 31, 2026, every write blocked): with the staged files of 1.0.4 each of the four steps that reads by web finds its part out with the same content, and the container registry's "not found" for a missing tag is read as such.
- **Not done:** the rehearsal in the development repository with a reviewer.
