# 1480 — Replay-only cases share one case cache per run

Status: OPEN.

## Outcome

A run of the case tests creates and deletes far fewer temporary folders: cases that only replay saved replies share one case cache per test process (or per job) instead of each case making and removing its own `biomcp-*/case-cache` folder, while cases that record, write the store or test the cache itself keep their own.

## Why

Relay's diagnosis of the overloaded Mac build machine (2026-12-11) found the case tests make 1,800+ temporary case-cache folders per run, which drives the file-system event daemon and the endpoint security agent to near a full core each. The gate change that reuses the job build cache is done; this is the next largest source of file churn.

## Starts from

The case runner in `crates/biomcp/tests/runner/` (each case's `env.root()` holds its own `case-cache/replay.sqlite`), and the cache tests that rely on that isolation (`cache_contention.rs`, `cache_errors.rs`, `article_pools.rs`). Measure the folder count per run before and after in one job.

## Keeps

Every case stays independent of order: a shared cache must hold only read-only replay data keyed so one case can never see another's writes. Cases that test the cache, locks, errors or recording keep a private cache. No case is skipped or weakened.

## Proof

The folder count per full case run, before and after, measured in a job; all cases pass, including when run in a shuffled order or in parallel.

## Report

What changed (runner only): a YAML case whose every step replays saved replies (no offline, hosted or HTTP step and no `cache_acquired`; 1,040 of 1,334 cases) now runs in an environment root an earlier case left, instead of making and deleting its own `biomcp-*` root with its home, config and cache folders. Each test process keeps a pool of idle roots, one case at a time per root. After a case passes, the runner deletes its case cache and puts the root back only if no clone of it is left and it holds exactly the empty `home` and `cache` folders and `config/biomcp/config.json`, which the next case overwrites before its first step. Otherwise the root is deleted. A failed case's root is always deleted. The pool is emptied when the run ends. Rust trials and every other case keep a fresh root.

Why the case cache itself is not shared: in replay mode the product writes every reply it reads into the case cache, and later steps read it back with `origin: cache`. A cache shared between cases would let one case read another's writes and change its reply. So every case still gets a new, private case cache. What cases now share is the root around it.

Measured with strace (mkdir/rmdir/unlink calls) over one full `cargo test -p biomcp --test cases` run, 4 threads, same host:

| | main 044dcb2 (job 409) | branch 6a00728 (job 414) |
| --- | --- | --- |
| folders created | 16,728 | 11,537 (-31%) |
| `biomcp-*` roots | 2,777 | 1,740 |
| case-cache folders | 1,834 | 1,826 |
| files deleted | 34,650 | 34,337 |

Most of the remaining churn is the 1,826 private case caches, the roots of the 800 or so Rust trials and non-replay cases, and the files SQLite writes in each case cache.

Independence: job 414 ran the whole suite twice, once with 4 threads under strace and once untraced with 8 threads, so cases met reused roots in different orders. Every YAML case passed both times. The same Rust trials failed on main under the same trace (job 409): `mcp-hosted/*` article and trial documents, `article-saves/explicit-original-files` and, under trace only, `drug-label-history/pdf-busy-after-match-leaves-history-open`. Each one is refused with a `--save` usage error, and none of them goes through the changed code. Lint for the test targets, format and docs check passed in job 414.
