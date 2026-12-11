# 1454 — Each crate's integration tests build as one program

Status: OPEN.

## Outcome

Each crate's integration tests build as one test program instead of one per file, so a check links a few programs instead of about 64.

## Why

Ian, 2026-12-10, through Jarvis: Rust links each `tests/*.rs` file as its own program and linking dominates build time across the shared machines (`skills/build-efficiency.md`). Core has about 64 such files across its crates.

## Starts from

- Starts from: the `tests/*.rs` files in each crate and the modules they share; how the Make targets and the case runner name test programs (`--test cases` and others); Relay's warm-cache work.

## Keeps

- Keeps: every test, its name and its filter; every Make target's command line still works or is updated with it.

## Proof

- Proof: the fast check and a full build of the test programs timed before and after on the same machine with the same core count (claim a saving only after measuring); the same test count before and after; the fast check.

- Starts from also: `repos/agents/skills/build-efficiency.md` and ThinkThen ticket 0957 (147 test programs to 19; the Rust stage 857 s to 475 s; test builds 170 s to 53 s).
