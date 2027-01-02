# 1761 — The PDF memory test measures BioMCP and not the test runner

Status: OPEN.

Milestone: 1.1
Reader: no, because it changes how one test measures memory and nothing that a user gets.

Worth: B. The stress stage of a release goes red by chance over it, on 1.0.4 as on 1.0.5.
Files: `crates/biomcp/tests/runner/pdf_child.rs`

## Outcome

The test of the PDF memory cap measures BioMCP's memory and never the test runner's.

## Problem

`fda-document-text/pdf-read-stopped-at-memory-cap` reads the peak memory of the program it has just started. For a moment after the start, Linux still shows the memory of the process that started it. Measured: 269 of 800 starts showed the starter's 320 MB on the first look. The test kept that as BioMCP's peak (182 and 288 MB against about 92 MB).

## Change

A look counts only once the started process runs the BioMCP program: `/proc/PID/exe` is read first, and Linux changes it together with the memory. The cap, the limit and the comparison stay.

## Proof

The case passes in 50 runs in a row beside the other stress cases. With the cap removed by a planted mistake it still fails.
