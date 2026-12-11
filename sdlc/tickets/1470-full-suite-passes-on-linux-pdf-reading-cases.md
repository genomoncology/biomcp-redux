# 1470 — Full suite passes on Linux: PDF-reading cases

Status: OPEN.

## Outcome

The full suite (`make full-suite`) passes on Linux as it does on the landing gate: every PDF-reading case (FDA documents, drug label history, drug approvals, MCP PDF reads, MCP parity) returns its document text, and the cause of the Linux failure is named and fixed where it lives.

## Why

Backstop #2 on GitHub (run 48673542657, Linux, main at 00b2a8d) failed 56 cases in the `coverage` stage, all reading PDFs: for example `fda-document-text/diagnostic/pdf-scanned-no-text.yaml` reports `/result/document/pages: expected 1, actual <missing>`, and `fda-documents.yaml` reports `/next/0/kind: expected "page", actual "section"`. The landing gate runs these cases on macOS and they pass. The open question is whether PDF reading is broken on Linux (a product bug that would reach Linux users and the hosted service) or only under the coverage-instrumented build (a harness bug). Relay question 997.

## Starts from

- Starts from: the failed log (`gh run view 48673542657 --repo genomoncology/biomcp-redux --log-failed`, around the `coverage` stage); `scripts/test_coverage.py`; how BioMCP reads a PDF (a child process? a sandbox? a bundled reader?) and how the coverage build finds or runs it; the case `fda-document-text/recorded-pdfs-read-the-same-in-child`.
- First question, answered with one job on Blue (Linux), not under coverage: run the `fda-document-text` cases with the ordinary debug build. If they fail there, it is a Linux product bug; if they pass, it is the coverage harness.

## Keeps

- Keeps: every case's assertions; coverage thresholds; the PDF reader's size and time limits.

## Proof

- Proof: the cause named with file and line; the `fda-document-text` and `drug-label-history` cases passing on Linux in the build the fix concerns; the fast check; and one manual dispatch of the backstop by the PM after landing.
