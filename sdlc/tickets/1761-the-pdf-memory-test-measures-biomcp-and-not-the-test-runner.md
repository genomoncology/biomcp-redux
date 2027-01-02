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

The case passes in 50 runs in a row beside the other stress cases. With a planted mistake, the parent holding 200 MB during the read, it still fails.

## Where this stands

Done: a look counts only when `/proc/PID/exe` can be read and isn't the test runner's own program. This holds for any selected executable. The cap, the limits and the comparison are unchanged.

Proven on the 1.0.5 line, where this file is the same: 50 of 50 rounds pass while 105 other stress cases run beside it. Before, it failed in round 7 of 20 alone, and with the released 1.0.4 program too. When the parent holds 200 MB, the case fails (289,624 KiB against 94,492 KiB).

**The case doesn't notice a missing cap**, before this change or after. With the cap removed it passes, because the call's 4-second time limit stops the read and the reply is the same refusal. Only the parent's memory is compared. Catching that needs a comparison of its own and isn't part of this ticket.

`pdf_hosted.rs` and `pdf_hosted_history.rs` share the early look: `held_worker` takes the server's memory for the worker's in 64 of 125 looks under load. That can't turn a case red. The server takes the reading slot before it starts the worker, and the memory limit is checked only after the overflow call has been answered. With the early look ruled out, the same two cases failed as often under a fourfold overload (25 of 25 rounds each way), always on their own 8-second limit. So nothing was changed there. It does mean that `pdf-worker-dies-with-server` sometimes stops the server before the worker runs. The worker's command line (`__pdf-read`) would tell the two apart.
