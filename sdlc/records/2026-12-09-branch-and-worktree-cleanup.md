# BioMCP repository hygiene: worktrees, branches and SDLC tidiness (2026-12-09)

Machine: the Beelink. Repositories: `repos/biomcp-redux`, `repos/biomcp-hosting`, `repos/biomcp-code-mode-redux`, `repos/biomcp-eval`. Nothing was pushed, nothing on a remote was changed, nothing was force-removed, and `rm` was never used.

## Verdict

The local clutter is cut by about two thirds and nothing was lost: 90 clean worktrees of landed work removed, 4 dead worktree records pruned, 301 local branches deleted (every tip is still on origin, and every name and SHA is saved for restore), and the core main checkout moved from a stale planning branch to current `main`. Disk used by `/home/ian/workspace/worktrees` fell from 70G to 50G; the BioMCP share that remains is about 10.5G in 55 folders.

What is left needs a PM decision, not more automation. The four items that matter:

1. 18 worktrees of landed tickets look "dirty" but hold no unsaved work (their files equal an older commit of their own branch). They block cleanup tools, including `pm clean`.
2. 153 free local branches of landed tickets (plus 15 more checked out in kept worktrees) hold pre-squash commits that exist nowhere else. Keeping or dropping that history is a policy call.
3. 122 remote branches on origin are safe to delete by the rule given (110 of them in core).
4. The three plans are stale in different ways, and `pm daily` leaves the first release blocker (1433) out of its lists.

## Counts before and after

| repo | worktrees before | after | local branches before | after | remote branches (unchanged) |
|---|---|---|---|---|---|
| biomcp-redux | 111 | 40 | 441 | 186 | 152 |
| biomcp-hosting | 23 | 15 | 45 | 19 | 11 |
| biomcp-code-mode-redux | 21 | 13 | 27 | 14 | 11 |
| biomcp-eval | 8 | 2 | 9 | 2 | 7 |
| total | 163 | 70 | 522 | 221 | 181 |

Worktree counts include each repo's main checkout. `du -sh /home/ian/workspace/worktrees`: 70G before, 50G after (that folder also holds other teams' worktrees, which were not touched).

Files that back these numbers, all under `/tmp/claude-1000/s/524781310522/scratchpad/assess/`:

- `hygiene-inventory.tsv`: the Step 1 table, state before any change (163 worktrees and main checkouts, 522 branches).
- `hygiene-inventory-after.tsv`: the same table after the cleanup.
- `hygiene-ticket-status.tsv`: status of every ticket (1,550 tickets) with its landing commit on main.
- `deleted-local-branches.tsv`: every deleted local branch with its full SHA and a ready restore command.
- `hygiene-remote-branches.tsv`: every remote branch with a verdict.
- `hyg/wt-remove.log`, `hyg/br-delete.log`, `hyg/dirty-explained.tsv`: the action logs.

## How ticket status was read

pm takes a ticket's status from the `Status:` line of its file (`pm item NNNN --json` returns the same value), and it reads the checkout it is run from. The core main checkout sat on a November planning branch, so `pm status` there said "2 open, 924 complete". Run from `worktrees/biomcp-redux-pm-main` it says "9 open, 30 withdrawn, 1339 complete". I therefore read every `sdlc/tickets/*.md` on `origin/main` directly and cross-checked each against squash commits on main whose subject starts with the ticket number. The counts match pm exactly: core 1,339 complete, 30 withdrawn, 9 open; hosting 139 complete, 8 open; code-mode 23 complete, 2 open (0013, 0018). biomcp-eval has no ticket files; its ticket branches use code-mode's numbers.

One trap for anyone repeating this: the `Landed:` line in a ticket names the reviewed branch tip, not the commit on main, so for most tickets it is not an ancestor of main. That is normal for squash landings, not a fault.

## What was changed

### Worktrees removed (90), with plain `git worktree remove`

Every one had an empty `git status --porcelain`, no running process inside it, and only rebuildable ignored files (`target/`, `node_modules/`, `__pycache__/`, `.ruff_cache/`). Git refused none.

| repo | path | branch | tip | why |
|---|---|---|---|---|
| biomcp-redux | `repos/biomcp-redux/.claude/worktrees/agent-a6e114b5619f71c8e` | `worktree-agent-a6e114b5619f71c8e` | 58d83b6da6 |  |
| biomcp-redux | `worktrees/biomcp-close-reviews` | `close-open-reviews` | 8763878419 |  |
| biomcp-redux | `worktrees/biomcp-code-mode-faults` | `land-1139` | a7286b502f | ticket 1139 complete |
| biomcp-redux | `worktrees/biomcp-exp-1391` | `experiment/1391-biodata-hour` | 64da3820ce | ticket 1391 withdrawn |
| biomcp-redux | `worktrees/biomcp-fable-review-ticket` | `ticket-fable-review-new` | ac8062cdf5 |  |
| biomcp-redux | `worktrees/biomcp-hpo-iea` | `land-1144` | e6f52b0448 | ticket 1144 complete |
| biomcp-redux | `worktrees/biomcp-land` | `t-1172` | a2bad12aa8 | ticket 1172 complete |
| biomcp-redux | `worktrees/biomcp-land-1382-1383-1381` | `land/1382-1383-1381` | 30ceadfc58 | ticket 1382 complete |
| biomcp-redux | `worktrees/biomcp-land-1403-1404` | `land/1403-1404` | 8107ccc3e2 | ticket 1403 complete |
| biomcp-redux | `worktrees/biomcp-land-b` | `land-1148` | f3872121f9 | ticket 1148 complete |
| biomcp-redux | `worktrees/biomcp-land-c` | `land-1145` | 3fe1e34219 | ticket 1145 complete |
| biomcp-redux | `worktrees/biomcp-land-d` | `land-1151` | adf68463f8 | ticket 1151 complete |
| biomcp-redux | `worktrees/biomcp-land-rf2` | `land-1181` | 2f04233d7a | ticket 1181 complete |
| biomcp-redux | `worktrees/biomcp-land-rf3` | `land-1189` | aa2754be6c | ticket 1189 complete |
| biomcp-redux | `worktrees/biomcp-land-rf4` | `land-1187` | ac0034a8a0 | ticket 1187 complete |
| biomcp-redux | `worktrees/biomcp-land2` | `land-1154` | 9d3430f4b9 | ticket 1154 complete |
| biomcp-redux | `worktrees/biomcp-pm-dec01-resume` | `pm/dec01-review-resume` | c010d5be47 |  |
| biomcp-redux | `worktrees/biomcp-pm-dec02` | `pm/1403` | 84b6c74036 | ticket 1403 complete |
| biomcp-redux | `worktrees/biomcp-pm-handoff` | `pm-handoff-20261117` | be96d8d400 |  |
| biomcp-redux | `worktrees/biomcp-reach-census` | `reach-census` | ec0f9c34f0 |  |
| biomcp-redux | `worktrees/biomcp-redux-1354` | `ticket/1354-gtr-get-unversioned-accession` | a1265ef037 | ticket 1354 complete |
| biomcp-redux | `worktrees/biomcp-redux-1355` | `ticket/1355-civic-map-combination-and-negative-statements` | de35322a3a | ticket 1355 complete |
| biomcp-redux | `worktrees/biomcp-redux-1356-review` | `ticket/1356-typed-mcp-catalog-size` | 3cde2e7f1e | ticket 1356 complete |
| biomcp-redux | `worktrees/biomcp-redux-1357` | `ticket/1357-drug-label-argument-rules` | 73f72fd2a8 | ticket 1357 complete |
| biomcp-redux | `worktrees/biomcp-redux-1357-review` | `review/1357` | 1587c7ba1d | ticket 1357 complete |
| biomcp-redux | `worktrees/biomcp-redux-1359` | `ticket/1359-agent-reply-polish-1-0` | c6d85f8524 | ticket 1359 complete |
| biomcp-redux | `worktrees/biomcp-redux-1359-review` | `ticket/1359-agent-reply-polish-1-0-review` | 46dceb28cb | ticket 1359 complete |
| biomcp-redux | `worktrees/biomcp-redux-1364` | `ticket/1364-cli-error-streams-and-flag-names` | 9080bf66d3 | ticket 1364 complete |
| biomcp-redux | `worktrees/biomcp-redux-1365` | `ticket/1365-cli-input-and-error-polish` | d4bf14082d | ticket 1365 complete |
| biomcp-redux | `worktrees/biomcp-redux-1378` | `ticket/1378-changed-proof-selector-build-dir` | 1ecc12c89f | ticket 1378 complete |
| biomcp-redux | `worktrees/biomcp-redux-1384` | `ticket/1384-handoff-check-runs-workspace-lint` | 21f156f531 | ticket 1384 complete |
| biomcp-redux | `worktrees/biomcp-redux-1385` | `ticket/1385-stress-list-matches-platform` | 6a4d156b6a | ticket 1385 complete |
| biomcp-redux | `worktrees/biomcp-redux-1386` | `ticket/1386-calamine-advisory-upgrade` | d992a400d5 | ticket 1386 complete |
| biomcp-redux | `worktrees/biomcp-redux-1387` | `ticket/1387-approvals-generic-name-match` | 60e98e7140 | ticket 1387 complete |
| biomcp-redux | `worktrees/biomcp-redux-1388` | `ticket/1388-label-history-refusal-names-missing-selectors` | f16925550d | ticket 1388 complete |
| biomcp-redux | `worktrees/biomcp-redux-1389` | `ticket/1389-label-excerpt-paging-next-call` | 1d5f59156d | ticket 1389 complete |
| biomcp-redux | `worktrees/biomcp-redux-1390` | `ticket/1390-suspect-search-too-broad-is-not-absent` | 49a226c436 | ticket 1390 complete |
| biomcp-redux | `worktrees/biomcp-redux-1393` | `ticket/1393-trials-map-to-biodata` | 6c275ff754 | ticket 1393 complete |
| biomcp-redux | `worktrees/biomcp-redux-1394` | `ticket/1394-faers-maude-map-to-biodata` | 1f558c27f1 | ticket 1394 complete |
| biomcp-redux | `worktrees/biomcp-redux-1396` | `ticket/1396-disease-article-on-biodata` | 184a05e090 | ticket 1396 complete |
| biomcp-redux | `worktrees/biomcp-redux-1397` | `ticket/1397-drug-name-pages-must-agree` | 7fc70bdda2 | ticket 1397 complete |
| biomcp-redux | `worktrees/biomcp-redux-1398` | `ticket/1398-citation-refused-edge-is-not-absent` | a65a19dbfc | ticket 1398 complete |
| biomcp-redux | `worktrees/biomcp-redux-1399` | `ticket/1399-docs-review-reply-gaps` | 6a0a652aca | ticket 1399 complete |
| biomcp-redux | `worktrees/biomcp-redux-1403` | `ticket/1403-label-history-find-agrees-across-phrasings` | 971d39c402 | ticket 1403 complete |
| biomcp-redux | `worktrees/biomcp-redux-1404` | `ticket/1404-drug-name-widening-skips-short-codes` | 85abd7830c | ticket 1404 complete |
| biomcp-redux | `worktrees/biomcp-redux-1410` | `ticket/1410-antibody-names-partial-mychem-failed` | 1af9ce14b1 | ticket 1410 complete |
| biomcp-redux | `worktrees/biomcp-redux-1412` | `ticket/1412-pgx-search-finds-brands-and-synonyms` | c41f2977ca | ticket 1412 withdrawn |
| biomcp-redux | `worktrees/biomcp-redux-1416` | `ticket/1416-replies-not-complete-when-part-unasked` | 3764ac976a | ticket 1416 complete |
| biomcp-redux | `worktrees/biomcp-redux-1418` | `ticket/1418-small-release-fixes` | a443011e80 | ticket 1418 complete |
| biomcp-redux | `worktrees/biomcp-redux-1420` | `ticket/1420-one-drug-name-resolver` | b13a1670a1 | ticket 1420 complete |
| biomcp-redux | `worktrees/biomcp-redux-1422` | `ticket/1422-label-choice-clinical-review` | f7e38dd21a | ticket 1422 complete |
| biomcp-redux | `worktrees/biomcp-redux-1424` | `ticket/1424-sweep-stale-needs-settled-ways` | 51f8aa0a78 | ticket 1424 complete |
| biomcp-redux | `worktrees/biomcp-redux-1427` | `ticket/1427-gene-rule-remaining-commands` | b28eeed5cb | ticket 1427 complete |
| biomcp-redux | `worktrees/biomcp-redux-1431` | `ticket/1431-drug-answer-same-under-load` | 6912ae114a | ticket 1431 complete |
| biomcp-redux | `worktrees/biomcp-redux-1431-review` | `review/1431` | 1ab9fa6153 | ticket 1431 complete |
| biomcp-redux | `worktrees/biomcp-redux-clig-review` | `(detached)` | 7d057d9f0a |  |
| biomcp-redux | `worktrees/biomcp-redux-core-doc-refresh-27c43260` | `fix/trial-reference-27c43260` | 81daf5a0f4 |  |
| biomcp-redux | `worktrees/biomcp-redux-integration-0690` | `integration/hosted-source-0690` | 76b744f0f1 | ticket 0690 complete |
| biomcp-redux | `worktrees/biomcp-redux-practice` | `(detached)` | 4dc9791bbe |  |
| biomcp-redux | `worktrees/biomcp-redux-review-1381` | `(detached)` | 7d0f975bcf | ticket 1381 complete; detached commit still held by refs/heads/land/1382-1383-1381 |
| biomcp-redux | `worktrees/biomcp-redux-review-1382` | `(detached)` | b92e99d0f6 | ticket 1382 complete; detached commit still held by refs/heads/land/1382-1383-1381 |
| biomcp-redux | `worktrees/biomcp-redux-review-1383` | `(detached)` | 64b8449b12 | ticket 1383 complete; detached commit still held by refs/heads/land/1382-1383-1381 |
| biomcp-redux | `worktrees/biomcp-redux-tickets-gh` | `(detached)` | 900a8d03ec |  |
| biomcp-redux | `worktrees/biomcp-scout-amend` | `land-1149` | 4ce48eeb63 | ticket 1149 complete |
| biomcp-redux | `worktrees/biomcp-tickets-rf` | `tickets-rf5` | aa2754be6c |  |
| biomcp-redux | `worktrees/biomcp-tix` | `(detached)` | 0aee1394e1 |  |
| biomcp-redux | `worktrees/reach-rulings` | `reach-rulings` | 0e81a60b38 |  |
| biomcp-redux | `worktrees/rev-1364` | `(detached)` | 52b91c882b | ticket 1364 complete |
| biomcp-hosting | `worktrees/biomcp-hosting-0149` | `land-0149` | bce2ac4604 | ticket 0149 complete |
| biomcp-hosting | `worktrees/biomcp-hosting-0152` | `ticket/0152-offline-seed-and-clingen-inventory` | 9117dfe0ed | ticket 0152 complete |
| biomcp-hosting | `worktrees/biomcp-hosting-deploy-1d24733` | `(detached)` | 1d24733fce |  |
| biomcp-hosting | `worktrees/biomcp-hosting-deploy-fcea3a5` | `(detached)` | fcea3a5bae |  |
| biomcp-hosting | `worktrees/hosting-0152-review` | `review/0152` | ec8114a237 | ticket 0152 complete |
| biomcp-hosting | `worktrees/hosting-pm` | `land-0127` | 875137c5db | ticket 0127 complete |
| biomcp-hosting | `worktrees/hosting-pm-dec02` | `(detached)` | ff57388514 |  |
| biomcp-code-mode-redux | `worktrees/biomcp-code-mode-redux-0005` | `ticket/0005-tasks-that-separate-good-from-poor` | 9d49892655 | ticket 0005 complete |
| biomcp-code-mode-redux | `worktrees/biomcp-code-mode-redux-0010` | `ticket/0010-three-tasks-diagnostics-rare-disease-computational` | d3007d2769 | ticket 0010 complete |
| biomcp-code-mode-redux | `worktrees/biomcp-code-mode-redux-0012` | `ticket/0012-baseline-ready` | a0fb6a101c | ticket 0012 complete |
| biomcp-code-mode-redux | `worktrees/code-mode-0014` | `ticket/0014-one-agent-uses-biomcp-fully` | 37faacad23 | ticket 0014 complete |
| biomcp-code-mode-redux | `worktrees/code-mode-0025` | `ticket/0025-confirmation-run-on-frozen-core` | 107bb2e05d | ticket 0025 complete |
| biomcp-code-mode-redux | `worktrees/code-mode-fault-fix-recheck` | `ticket/0025-fault-fix-recheck` | 3f8fa211b3 | ticket 0025 complete |
| biomcp-code-mode-redux | `worktrees/code-mode-pm-0025` | `(detached)` | fdac3d765e | ticket 0025 complete |
| biomcp-code-mode-redux | `worktrees/code-mode-rerun-1` | `wip/rerun-fix` | 974a0ed5a4 |  |
| biomcp-code-mode-redux | `worktrees/codemode-pm-dec02` | `pm/dec02-share` | 31ba91644b |  |
| biomcp-eval | `worktrees/biomcp-eval-0022` | `ticket/0022-refresh-round-keys-live` | 9d35bd7bd7 |  |
| biomcp-eval | `worktrees/biomcp-eval-0023` | `ticket/0023-final-1-0-qualification-run` | 332ab1e24c |  |
| biomcp-eval | `worktrees/biomcp-eval-0023-q11` | `ticket/0023-q11-rerun` | 24247b3dcc |  |
| biomcp-eval | `worktrees/biomcp-eval-0024` | `ticket/0024-share-checker-subshell-invocations` | 332ab1e24c | che/ |
| biomcp-eval | `worktrees/biomcp-eval-0025` | `ticket/0025-confirmation-run-on-frozen-core` | de6c573028 |  |
| biomcp-eval | `worktrees/eval-0025-land` | `land/0025` | 4eee54614a |  |

### Dead worktree records pruned (4), with `git worktree prune`

Their folders were already gone: core `.../scratchpad/review-main`, `.../scratchpad/wt1400`, `/tmp/claude-1000/rv1372`; hosting `.../scratchpad/hosting`.

### Local branches deleted (301)

Core 255, hosting 26, code-mode 13, eval 7. Each was checked out nowhere, and its tip was either an ancestor of `origin/main` or contained in a branch on origin (checked against a fresh `git ls-remote`, which matched the remote-tracking refs exactly). The list with full SHAs and restore commands is in `/tmp/claude-1000/s/524781310522/scratchpad/assess/deleted-local-branches.tsv`.

One dependency to know before deleting remote branches: some of these local branches were safe only because a remote branch holds their commits. If the PM later deletes that remote branch, the commits survive only until git's garbage collection.

### Main checkouts

- `repos/biomcp-redux`: was on `planning/channel-access-outcome-20261110` at c527d0468 (an ancestor of main, 1,234 commits behind). Now on `main` at 5be130bd5, level with origin. Untracked and left alone: `T` (757 bytes, a failed variant-recurrence reply saved on 2026-11-27, looks like a stray shell redirect) and `.claude/worktrees/` (now an empty folder; its one agent worktree was clean, an ancestor of main, and was removed).
- `repos/biomcp-hosting`, `repos/biomcp-eval`: already on `main` and level with origin, clean.
- `repos/biomcp-code-mode-redux`: already on `main` and level. Untracked and left alone: `findings.json` (103 bytes, 2026-11-19).
- No repo has a stash.

### One thing to tell whoever is running code-mode job j59852

A job under code-mode ticket 0025 (j59852, started 13:51 on the Beelink at commit 3f8fa211b) was started minutes after I removed the three clean 0025 worktrees (`code-mode-0025`, `code-mode-fault-fix-recheck`, `code-mode-pm-0025`) and deleted the local branch `ticket/0025-fault-fix-recheck`. The job runs in its own folder (`jobs/biomcp-code-mode-redux-0025`), which I did not touch, and it was still running when I checked. The branch is still on origin at the same commit; `git -C repos/biomcp-code-mode-redux worktree add ../../worktrees/code-mode-fault-fix-recheck origin/ticket/0025-fault-fix-recheck` restores the checkout if someone wants it.

## What was kept, and why

### Worktrees kept (66, plus the 4 main checkouts)

#### Keep list (named in the brief) (4)

| repo | path | branch | tip | last commit | note |
|---|---|---|---|---|---|
| biomcp-redux | `worktrees/biomcp-redux-planning-1.1` | `1.1` | e294559252 | 2026-11-11 | keep list (planning-1.1) |
| biomcp-redux | `worktrees/biomcp-redux-pm-main` | `(detached)` | 5be130bd52 | 2026-12-09 | keep list (pm-main) |
| biomcp-redux | `worktrees/biomcp-redux-release-1.0` | `release/1.0` | 54151cf95e | 2026-11-04 | keep list (release-1.0) |
| biomcp-hosting | `worktrees/biomcp-hosting-planning-1.1` | `1.1` | ae14f28b9a | 2026-11-11 | keep list (planning-1.1) |

#### Open or paused ticket (12)

| repo | path | branch | tip | last commit | note |
|---|---|---|---|---|---|
| biomcp-redux | `worktrees/biomcp-redux-0294` | `ticket/0294-history-append-preparation` | 2f0f512425 | 2026-11-09 | open ticket 0294; on origin under same name: Y; in a remote branch: Y |
| biomcp-redux | `worktrees/biomcp-redux-0401` | `ticket/0401-refresh-docs-site` | abef628c30 | 2026-12-04 | open ticket 0401; on origin under same name: N; in a remote branch: Y |
| biomcp-redux | `worktrees/biomcp-redux-0401-b` | `ticket/0401-docs-b` | 5f5d63e08d | 2026-12-03 | open ticket 0401; on origin under same name: N; in a remote branch: Y |
| biomcp-redux | `worktrees/biomcp-redux-0401-c` | `work/0401-docs-c` | a7a80212b0 | 2026-12-03 | open ticket 0401; on origin under same name: N; in a remote branch: Y |
| biomcp-redux | `worktrees/biomcp-redux-1028-enrichment` | `ticket/1028-gene-set-enrichment` | 168d20e7d2 | 2026-11-17 | open ticket 1028; on origin under same name: Y; in a remote branch: Y |
| biomcp-redux | `worktrees/biomcp-redux-1400` | `ticket/1400-biodata-reference-on-docs-site` | 902b17d067 | 2026-12-04 | open ticket 1400; on origin under same name: Y; in a remote branch: Y |
| biomcp-redux | `worktrees/biomcp-redux-1406` | `ticket/1406-how-to-use-the-mcp` | 8fc8c49c82 | 2026-12-08 | open ticket 1406; on origin under same name: Y; in a remote branch: Y |
| biomcp-redux | `worktrees/biomcp-redux-1419` | `ticket/1419-help-examples-use-saved-replies` | 271370946c | 2026-12-08 | open ticket 1419; on origin under same name: N; in a remote branch: Y |
| biomcp-hosting | `worktrees/biomcp-hosting-0058` | `ticket/0058-pin-final-biomcp-one-release` | 64fa071bfe | 2026-11-07 | open ticket 0058; on origin under same name: Y; in a remote branch: Y |
| biomcp-hosting | `worktrees/biomcp-hosting-0058-preflight` | `ticket/0058-prepare-domain-rollout` | 2a9c6e80a7 | 2026-11-16 | open ticket 0058; on origin under same name: Y; in a remote branch: Y |
| biomcp-hosting | `worktrees/biomcp-hosting-0058-prep` | `prep/0058-repin-dryrun` | 17b257ae5e | 2026-12-02 | open ticket 0058; on origin under same name: Y; in a remote branch: Y |
| biomcp-hosting | `worktrees/biomcp-hosting-0058-rollout-ab8b3659` | `(detached)` | 92c8c79b29 | 2026-11-10 | open ticket 0058; on origin under same name: N; in a remote branch: N |

#### Uncommitted files that are real work (1)

| repo | path | branch | tip | last commit | note |
|---|---|---|---|---|---|
| biomcp-eval | `worktrees/biomcp-eval-fault-fix-recheck` | `fault-fix-recheck` | de6c573028 | 2026-12-03 | real uncommitted work: staged=3, unstaged=2 |

#### Shown as uncommitted, but the files equal an older commit of the same branch (stale checkout of a landed ticket) (18)

| repo | path | branch | tip | last commit | note |
|---|---|---|---|---|---|
| biomcp-redux | `worktrees/biomcp-redux-1353-review` | `ticket/1353-disease-validity-descendant-curations` | dcdc388c24 | 2026-12-02 | ticket 1353 complete; 47 staged paths; files equal `abe2cbdd2 Keep exact fallback complete and note the descenda` |
| biomcp-redux | `worktrees/biomcp-redux-1356` | `ticket/1356-typed-mcp-catalog-size` | 3cde2e7f1e | 2026-12-02 | ticket 1356 complete; 7 staged paths; files equal `67dba5d96 Validate named case replies with discovered schema` |
| biomcp-redux | `worktrees/biomcp-redux-1362` | `ticket/1362-reader-upgrade-guide-and-readme-front` | ffc95f359f | 2026-12-02 | ticket 1362 complete; 3 staged paths; files equal `16bc13519 Merge remote-tracking branch 'origin/main' into ti` |
| biomcp-redux | `worktrees/biomcp-redux-1363` | `ticket/1363-help-and-skill-polish-1-0` | 32f2f8a85f | 2026-12-02 | ticket 1363 complete; 25 staged paths; files equal `b93c47d3c Merge remote-tracking branch 'origin/main' into ti` |
| biomcp-redux | `worktrees/biomcp-redux-1375` | `ticket/1375-combined-results-share-a-revision` | a9e416cd1e | 2026-12-02 | ticket 1375 complete; 2 staged paths; files equal `b1ee316ec Merge remote-tracking branch 'origin/main' into ti` |
| biomcp-redux | `worktrees/biomcp-redux-1376` | `ticket/1376-currency-check-on-every-current-route` | 872beb3dff | 2026-12-02 | ticket 1376 complete; 1 staged paths; files equal `e185fe87e Merge remote-tracking branch 'origin/main' into ti` |
| biomcp-redux | `worktrees/biomcp-redux-1411` | `ticket/1411-pubmed-search-survives-odd-synonyms` | 09cf2968c1 | 2026-12-08 | ticket 1411 complete; 166 staged paths; files equal `ce9e7a251 Escape quotes where the provider can, and make the` |
| biomcp-redux | `worktrees/biomcp-redux-1414` | `ticket/1414-label-section-checks-other-labels` | 968505bb79 | 2026-12-08 | ticket 1414 complete; 35 staged paths; files equal `7f0660da6 Merge remote-tracking branch 'origin/main' into ti` |
| biomcp-redux | `worktrees/biomcp-redux-1417` | `ticket/1417-ids-and-names-in-other-forms` | 1216dc74f8 | 2026-12-09 | ticket 1417 complete; 68 staged paths; files equal `0ea90555a Merge origin/main into ticket/1417-ids-and-names-i` |
| biomcp-redux | `worktrees/biomcp-redux-1421` | `ticket/1421-one-gene-name-rule` | dfe9942f62 | 2026-12-08 | ticket 1421 complete; 24 staged paths; files equal `f0131ad12 Merge remote-tracking branch 'origin/main' into ti` |
| biomcp-redux | `worktrees/biomcp-redux-1423` | `ticket/1423-article-pmcid-without-pmid` | e02045c8c8 | 2026-12-08 | ticket 1423 complete; 30 staged paths; files equal `d5389b9b8 Merge remote-tracking branch 'origin/main' into ti` |
| biomcp-redux | `worktrees/biomcp-redux-1425` | `ticket/1425-docs-launch-fixes` | b0125917d8 | 2026-12-08 | ticket 1425 open; 7 staged paths; files equal `fd4aef556 Fit the get drug ranking help within the drug help` |
| biomcp-redux | `worktrees/biomcp-redux-1426` | `ticket/1426-drug-names-never-usage-errors` | b739b91e88 | 2026-12-08 | ticket 1426 complete; 41 staged paths; files equal `08849dd8e Re-record the 1426 name case and the combination c` |
| biomcp-redux | `worktrees/biomcp-redux-1428` | `ticket/1428-brand-product-listings-in-get-drug` | 09cfd5a6fc | 2026-12-09 | ticket 1428 complete; 22 staged paths; files equal `f4aa0dabd Review the synonym-field and application-number ab` |
| biomcp-redux | `worktrees/biomcp-redux-1429` | `ticket/1429-gtr-sync-default-time-limit` | 8cba81db63 | 2026-12-09 | ticket 1429 complete; 65 staged paths; files equal `aecb0505e Wrap the sync help line` |
| biomcp-redux | `worktrees/biomcp-redux-1430` | `ticket/1430-same-question-notices` | bdb6f77079 | 2026-12-09 | ticket 1430 complete; 314 staged paths; files equal `4753751c1 Prove the unread HGNC note on a companion search w` |
| biomcp-redux | `worktrees/rev-1368` | `ticket/1368-drug-label-friction-after-regrade` | 65d4d4c058 | 2026-12-02 | ticket 1368 complete; 5 staged paths; files equal `907062d41 Test that stale openFDA rows stay partial after a ` |
| biomcp-hosting | `worktrees/biomcp-hosting-0160` | `ticket/0160-launch-pages-final` | 1513cce9d1 | 2026-12-08 | ticket 0160 complete; 7 staged paths; files equal `4a104b0 Keep the Makefile within its size ceiling` |

#### Detached review checkouts of landed tickets whose commit no branch or tag holds (8)

| repo | path | branch | tip | last commit | note |
|---|---|---|---|---|---|
| biomcp-redux | `worktrees/biomcp-redux-1354-review` | `(detached)` | 6f11eb3a4d | 2026-12-02 | ticket 1354 complete; `Check the unversioned GTR current-version path over typed MC` |
| biomcp-redux | `worktrees/biomcp-redux-1355-review` | `(detached)` | 598d7f84aa | 2026-12-02 | ticket 1355 complete; `Explain CIViC therapy interaction values in the statement sc` |
| biomcp-redux | `worktrees/biomcp-redux-fix-1379-lander` | `(detached)` | 7a6ffc26d3 | 2026-12-03 | ticket 1379 complete; `Exercise the installer version probe in the release fixture` |
| biomcp-redux | `worktrees/biomcp-redux-review-1373` | `(detached)` | 2d54787e70 | 2026-12-02 | ticket 1373 complete; `Merge remote-tracking branch 'origin/main' into ticket/1373-` |
| biomcp-redux | `worktrees/biomcp-redux-review-1378` | `(detached)` | 4f3840c931 | 2026-12-02 | ticket 1378 complete; `Select proofs for the feature list and the case catalog` |
| biomcp-redux | `worktrees/biomcp-redux-review-1379` | `(detached)` | 5e76fbe624 | 2026-12-03 | ticket 1379 complete; `Accept 0.9 build suffix when checking a requested installer ` |
| biomcp-redux | `worktrees/biomcp-redux-review-1380` | `(detached)` | 2354663137 | 2026-12-03 | ticket 1380 complete; `Merge remote-tracking branch 'origin/main' into ticket/1380-` |
| biomcp-redux | `worktrees/review-1370` | `(detached)` | 67ee6bcccb | 2026-12-02 | ticket 1370 complete; `Read export assertions without indexing` |

#### Eligible for removal, kept by judgment (5)

| repo | path | branch | tip | last commit | note |
|---|---|---|---|---|---|
| biomcp-redux | `worktrees/biomcp-redux-docs-review` | `(detached)` | 159a953429 | 2026-12-08 | eligible (detached, commit contained in remote branch origin/ticket/0401-refresh-docs-site) but kept by my judgment |
| biomcp-hosting | `worktrees/biomcp-hosting-pm-main` | `(detached)` | 83a6680fd7 | 2026-12-04 | eligible (tip is ancestor of origin/main) but kept by my judgment |
| biomcp-code-mode-redux | `worktrees/code-mode-pm` | `pm-cm` | 91eb13caa4 | 2026-11-23 | eligible (tip is ancestor of origin/main) but kept by my judgment |
| biomcp-code-mode-redux | `worktrees/code-mode-r1-cf9a` | `(detached)` | 4f16a9d8f4 | 2026-11-23 | eligible (detached, commit contained in remote branch origin/wip/pilot-b) but kept by my judgment |
| biomcp-code-mode-redux | `worktrees/code-mode-r2` | `(detached)` | 40bc125f3d | 2026-11-23 | eligible (detached, commit contained in remote branch origin/wip/pilot-b) but kept by my judgment |

#### No ticket, tip not on main (purpose unknown or unlanded) (6)

| repo | path | branch | tip | last commit | note |
|---|---|---|---|---|---|
| biomcp-redux | `worktrees/biomcp-redux-lane-a-merged` | `proof/lane-a-merged` | b3815ab04a | 2026-11-07 | tip on origin: Y; `Merge remote-tracking branch 'origin/ticket/0741-drug-card-k` |
| biomcp-redux | `worktrees/biomcp-redux-release-triage` | `release/2026-11-09-final-qualification` | 3271fac52e | 2026-11-09 | tip on origin: Y; `Add idea 0790-cover-background-refresh-freshness-rechecks-ag` |
| biomcp-hosting | `worktrees/biomcp-hosting-pm-20261118` | `pm/hosting-release-20261118` | d20a85e8c4 | 2026-11-22 | tip on origin: Y; `Plan the hosted source key and preference upgrade` |
| biomcp-code-mode-redux | `worktrees/code-mode-pilot-b` | `wip/pilot-b` | f873f45cc7 | 2026-11-23 | tip on origin: Y; `Add the 0.9.3 CLI comparison` |
| biomcp-code-mode-redux | `worktrees/code-mode-pilot-c` | `wip/pilot-c` | 71da214ec9 | 2026-11-23 | tip on origin: Y; `Pin the exact GWAS association record` |
| biomcp-code-mode-redux | `worktrees/code-mode-r3` | `wip/round-3-probe` | e67c49ba7c | 2026-11-23 | tip on origin: Y; `Record the round 3 probe` |

#### In use (1)

| repo | path | branch | tip | last commit | note |
|---|---|---|---|---|---|
| biomcp-hosting | `worktrees/hosting-docs-restart` | `ticket/docs-site-restart` | 0a8148440b | 2026-11-27 | a running process had its working folder here; branch belongs to open hosting ticket 0128 |

#### pm-owned job and landing checkouts outside `worktrees/` (11)

| repo | path | branch | tip | last commit | note |
|---|---|---|---|---|---|
| biomcp-hosting | `/home/ian/.local/share/pm/landings/biomcp-hosting/2dcd89ba-c5e4-46f9-9fec-21dd8c5c76a1` | `pm/landing/2dcd89ba-c5e4-46f9-9fec-21dd8c5c76a1` | 5398e029af | 2026-12-03 | ticket - ; tip on origin: Y |
| biomcp-hosting | `/home/ian/.local/share/pm/landings/biomcp-hosting/3c5ae8ce-c755-434b-be2b-70b1ba8a7547` | `pm/landing/3c5ae8ce-c755-434b-be2b-70b1ba8a7547` | 10a6a83066 | 2026-12-04 | ticket - ; tip on origin: Y |
| biomcp-hosting | `jobs/biomcp-hosting-0058` | `(detached)` | f761b25411 | 2026-11-17 | ticket 0058 open; tip on origin: Y |
| biomcp-hosting | `jobs/biomcp-hosting-0128` | `(detached)` | 0a8148440b | 2026-11-27 | ticket 0128 open; tip on origin: Y |
| biomcp-hosting | `jobs/biomcp-hosting-0128-j46727` | `(detached)` | 6f5e31a03b | 2026-11-24 | ticket 0128 open; tip on origin: Y |
| biomcp-code-mode-redux | `/home/ian/.local/share/pm/landings/biomcp-code-mode-redux/26311caa-a45d-4f75-9498-f12e9b7dfdc8` | `pm/landing/26311caa-a45d-4f75-9498-f12e9b7dfdc8` | 5ab7167e4b | 2026-11-18 | ticket 9498 ; tip on origin: Y |
| biomcp-code-mode-redux | `/home/ian/.local/share/pm/landings/biomcp-code-mode-redux/291f98d6-1a97-4225-a977-6a2dd28effe8` | `pm/landing/291f98d6-1a97-4225-a977-6a2dd28effe8` | 0b5e9474ff | 2026-11-19 | ticket 4225 ; tip on origin: Y |
| biomcp-code-mode-redux | `/home/ian/.local/share/pm/landings/biomcp-code-mode-redux/c8b910af-a555-4b9b-9edc-49e3aeafc9d7` | `pm/landing/c8b910af-a555-4b9b-9edc-49e3aeafc9d7` | 8b8d1cb5fa | 2026-11-18 | ticket - ; tip on origin: Y |
| biomcp-code-mode-redux | `jobs/biomcp-code-mode-redux-0013` | `(detached)` | f933b6d1e4 | 2026-11-21 | ticket 0013 open; tip on origin: Y |
| biomcp-code-mode-redux | `jobs/biomcp-code-mode-redux-0018` | `(detached)` | 4be280d09c | 2026-11-28 | ticket 0018 open; tip on origin: Y |
| biomcp-code-mode-redux | `jobs/biomcp-code-mode-redux-0025` | `(detached)` | 3f8fa211b3 | 2026-12-03 | ticket 0025 complete; tip on origin: Y |

Notes on these groups:

- **Stale checkouts (18).** In each, the branch was moved forward from another checkout (a review worktree or the lander), so git shows the difference between the old files and the new tip as staged changes. I compared the files with the branch's own history: all 18 equal an earlier commit of the same branch exactly, so there is no unsaved work. The brief forbids touching a worktree with uncommitted files, so they stay. `pm clean` keeps them too ("uncommitted changes"), so they will sit there until someone runs `git reset --hard` in each or force-removes them. 16 belong to landed tickets; `biomcp-redux-1425` is an open ticket and `biomcp-hosting-0160` landed.
- **Real uncommitted work (1).** `worktrees/biomcp-eval-fault-fix-recheck`: two new files (`results/1.0/fault-fix-recheck.md`, `sdlc/records/2026-12-03-fault-fix-recheck.md`) and an edit to `results/1.0/README.md`, staged, with 14 more unstaged lines. Neither new file is on eval's main. Main does carry a later commit "Record the GLM pv-2 fault-fix check on core 8107ccc3e", so this may be a superseded draft; someone who knows the run should look before it is dropped.
- **Detached review checkouts (8).** Tickets 1354, 1355, 1370, 1373, 1378, 1379 (two), 1380 are all landed, and the brief would allow removal. I kept them because no branch or tag holds the checked-out commit, so removal would orphan a reviewed commit. If the PM does not want the pre-squash review commits, these are safe to remove.
- **Kept by judgment (5).** `biomcp-hosting-pm-main` and `code-mode-pm` look like the hosting and code-mode PMs' working checkouts, the same role as the named `biomcp-redux-pm-main`. `biomcp-redux-docs-review` is a review checkout of the open 0401 docs branch. `code-mode-r1-cf9a` and `code-mode-r2` sit on the `wip/pilot-b` line, whose purpose I could not determine.
- **Open-ticket worktrees behind origin.** `biomcp-redux-0401` (abef628c3) and `biomcp-redux-1419` (271370946) are behind their branches on origin (`ticket/0401-refresh-docs-site` is at 8fc8c49c8, `ticket/1419-...` at dc6a2054f). Nothing is lost, but anyone resuming there must pull first.
- **pm-owned checkouts (11).** Five landing folders under `~/.local/share/pm/landings/` and six job folders under `/home/ian/workspace/jobs/` (about 4.4G: hosting 0058 1.1G, hosting 0128 1.7G plus 875M, code-mode 0013, 0018, 0025 about 240M each). All clean. They belong to pm, so I left them; `pm lanes` also lists seven core lanes and one hosting lane whose worktrees are missing (0586, 0588, 0589, 0590, 0593, 0778, lane-0600, hosting 0058), which is stale lane state in pm's database.

### Local branches kept (221)

**biomcp-code-mode-redux: UNPUSHED, ticket landed (pre-squash history, local only) (6)**

`ticket/0005-tasks-that-separate-good-from-poor` 9d4989265, `ticket/0010-three-tasks-diagnostics-rare-disease-computational` d3007d276, `ticket/0012-baseline-ready` a0fb6a101, `ticket/0014-one-agent-uses-biomcp-fully` 37faacad2, `ticket/0017-correct-six-path-cost-and-fact-report` 8b174e772, `ticket/0025-confirmation-run-on-frozen-core` 107bb2e05

**biomcp-code-mode-redux: checked out in a kept worktree (7)**

- `pm-cm` 91eb13caa4 (2026-11-23) : Record the BioMCP-Eval repo goal
- `pm/landing/26311caa-a45d-4f75-9498-f12e9b7dfdc8` 5ab7167e4b (2026-11-18) ticket 9498: 0005-tasks-that-separate-good-from-poor
- `pm/landing/291f98d6-1a97-4225-a977-6a2dd28effe8` 0b5e9474ff (2026-11-19) ticket 4225: 0008-hard-task-that-fits-and-unfinished-runs-scored
- `pm/landing/c8b910af-a555-4b9b-9edc-49e3aeafc9d7` 8b8d1cb5fa (2026-11-18) : 0004-pilot-three-tasks-both-agents
- `wip/pilot-b` f873f45cc7 (2026-11-23) : Add the 0.9.3 CLI comparison
- `wip/pilot-c` 71da214ec9 (2026-11-23) : Pin the exact GWAS association record
- `wip/round-3-probe` e67c49ba7c (2026-11-23) : Record the round 3 probe

**biomcp-code-mode-redux: main (1)**

- `main` 463d91011b (2026-12-03) : 0025-confirmation-run-on-frozen-core

**biomcp-eval: checked out in a kept worktree (1)**

- `fault-fix-recheck` de6c573028 (2026-12-03) : Record the frozen-core persona confirmation

**biomcp-eval: main (1)**

- `main` d1cc2dc7c3 (2026-12-04) : Record the GLM pv-2 fault-fix check on core 8107ccc3e

**biomcp-hosting: UNPUSHED, ticket landed (pre-squash history, local only) (7)**

`rev/0153` 7524aa4d5, `rev/0154` e5a775710, `review/0152` ec8114a23, `ticket/0085-prepare-final-core-and-wrapper` c49c21e04, `ticket/0086-refresh-final-core-release-provenance` 8bd118a9c, `ticket/0152-offline-seed-and-clingen-inventory` 9117dfe0e, `ticket/0154-deploy-digest-runbook` e20858328

**biomcp-hosting: checked out in a kept worktree (9)**

- `1.1` ae14f28b9a (2026-11-11) : Declare the beta milestone
- `pm/hosting-release-20261118` d20a85e8c4 (2026-11-22) : Plan the hosted source key and preference upgrade
- `pm/landing/2dcd89ba-c5e4-46f9-9fec-21dd8c5c76a1` 5398e029af (2026-12-03) : 0157-repin-final-core
- `pm/landing/3c5ae8ce-c755-434b-be2b-70b1ba8a7547` 10a6a83066 (2026-12-04) : 0157-repin-final-core
- `prep/0058-repin-dryrun` 17b257ae5e (2026-12-02) ticket 0058: Update the documented core pin
- `ticket/0058-pin-final-biomcp-one-release` 64fa071bfe (2026-11-07) ticket 0058: Record the action logging ruling
- `ticket/0058-prepare-domain-rollout` 2a9c6e80a7 (2026-11-16) ticket 0058: Record passing LIVE Google redirect checks on both domains
- `ticket/0160-launch-pages-final` 1513cce9d1 (2026-12-08) ticket 0160: Say how the privacy page records a request without a method
- `ticket/docs-site-restart` 0a8148440b (2026-11-27) : Show ChEMBL indications again and each tool's catalog hints

**biomcp-hosting: main (1)**

- `main` a06a1979a7 (2026-12-09) : Add the Relay gate settings

**biomcp-hosting: open ticket, tip on origin (2)**

- `pm/0155` c00ca0e529 (2026-12-03) ticket 0155: File 0155 for the first refresh after launch
- `ticket/0058-final-core-2d2dbda17` 4537a6c9a8 (2026-11-09) ticket 0058: Record final core Quick validation with current clinical cautions

**biomcp-redux: UNPUSHED, no landed ticket (4)**

- `archive/2026-11-09/0789-accepted-657569166` 657569166d (2026-11-09) ticket 2026: Scope peer closure checks to the owning bundle target
- `archive/2026-11-09/0791-accepted-22cff14e4` 22cff14e48 (2026-11-09) ticket 2026: Observe cancellation only for the admitted hosted refresh
- `proof/native-skillflows-prepared` 002053caba (2026-10-30) : Merge commit '9714f89d6eae0b1e212a48be330afd13f8b2afb0' into HEAD
- `slice-article` d110a80979 (2026-10-24) : Revise the article slice design after review

**biomcp-redux: UNPUSHED, ticket landed (pre-squash history, local only) (140)**

`exp536-0757-opus` 4aa2d272f, `exp536-0757-opus2` 421b06d85, `exp536-0757-sonnet` 103551df1, `exp536-0757-sonnet2` 7d2b54c51, `land/0457-0512` 729f84ba3, `land/0496-0509` 0d41d0ba3, `land/0510-0511` 08306316a, `land/1357-batch-20261202` 2ece4284d, `land/1359-batch-20261202` 079882d20, `land/1382-1383-1381` 30ceadfc5, `proof/0454-reply-diff-calibration` 298e6499d, `proof/0998-base` 8900f6556, `rehearsal-0642-0666-757ace1f8e61` deb72f7ef, `rehearsal-0642-0666-dea3f1389c15` 696d2b5da, `rehearsal-0642-73468d1d1391` f025e763d, `review/0837` e5a78256c, `review/1357` 1587c7ba1, `review/1431` 1ab9fa615, `ticket/0293-final-release-rehearsal` 7eb644cde, `ticket/0649-pi-namespace-discovery` 59c95e3aa, `ticket/0676-hosted-schema-hides-disabled-source-fields` e94239839, `ticket/0695-noncommercial-captures-become-synthetic` 7d50f6858, `ticket/0697-public-release-text-and-limits` 14e4d3b57, `ticket/0721-variant-recurrence` e6d1549c3, `ticket/0724-source-text-arrives-clean` 38c81dfce, `ticket/0735-author-lists-stay-bounded` 082edc6e7, `ticket/0743-silent-error-drops-stay-visible` 0250747b0, `ticket/0745-one-python-version-for-tools` 98e8a6276, `ticket/0749-article-search-key-reads-match-called-sources` d0f18a16c, `ticket/0763-mcp-offers-one-typed-tool-per-entity` 222911561, `ticket/0767-mutation-survivors` a2635192c, `ticket/0778-exercise-fetch-cache-in-release-mutations` 57b7a89f5, `ticket/0825-fda-filters` 78bae8f4e, `ticket/0830-widen` 3c42cc3e5, `ticket/0837-reply-once` e67918840, `ticket/0838-fields` c65d9cef6, `ticket/0842-rekey-secret-ignores` c8a493e59, `ticket/0843-chembl-wait` 3e7cf42c3, `ticket/0850-provider-names` d3657705e, `ticket/0851-label-case` 9c4c4d787, `ticket/0855-drug-once` 1609142c3, `ticket/0856-variant-spellings` 08a8640bd, `ticket/0858-say-why` 8abbad84d, `ticket/0860-errors` df398269e, `ticket/0862-civic` f77c8ebe9, `ticket/0877-recall-fields` ce4e04559, `ticket/0878-plain-codes` 5d8b74001, `ticket/0879-ema-sections` e8b3ef4dd, `ticket/0880-skill-coaching` 71f45ae6d, `ticket/0881-across-markets` bb0263eff, `ticket/0882-label-continues` e9da92745, `ticket/0884-label-budget` deebb6252, `ticket/0892-transcript-fit-quick` 8d0835479, `ticket/0905-size-headroom` 6876ad49b, `ticket/0907-regions-visible` 3783419ee, `ticket/0928-serious-rows` 36dfb6598, `ticket/0942-inner-page-totals` 546424721, `ticket/0952-fetch-backslash-proof` f679c1fe0, `ticket/0981-biodata-main-pin` 18f5d2bf0, `ticket/0987-saved-hosted-hardening` 57bd9a929, `ticket/1006-skill-data-routes` fdfbc8999, `ticket/1007-nci-code-examples` 013d1a8ca, `ticket/1008-civic-significance` 4f58f04b9, `ticket/1009-clinvar-kind` 07773dd0b, `ticket/1010-section-counts` daeef89b8, `ticket/1011-empty-names-ask` 85df87989, `ticket/1012-faers-counts` e48d1ea2f, `ticket/1013-ddinter-level-counts` 6de150c09, `ticket/1014-article-affiliation` a94aae869, `ticket/1015-citations-order` bbe5572c0, `ticket/1016-article-licences` 7682b1b98, `ticket/1017-label-application` 3cb0d0611, `ticket/1018-sponsor-collaborators` 92cb11682, `ticket/1019-510k-count` b64b74a13, `ticket/1020-cell-line-disease-exact` 8679da417, `ticket/1021-drug-atc` cf664bb64, `ticket/1022-section-totals` 2e6be28cc, `ticket/1023-ddinter-unlisted-pair` eba5e547c, `ticket/1024-assertion-record` 747da221a, `ticket/1025-value-proof-paging` d964ef342, `ticket/1026-variant-section-totals` 500066a41, `ticket/1027-who-eml` 17d39f937, `ticket/1029-string-partners` 95f584612, `ticket/1030-chembl-target-counts` 6290ca543, `ticket/1031-study-cna-counts` d0f5a6615, `ticket/1032-nih-reporter` 3d85253dd, `ticket/1033-drug-space-ids` e3fd5b6b8, `ticket/1034-replay-name-lookups` 9903b6625, `ticket/1035-replay-leg-time` 01ce15185, `ticket/1036-protein-all-replay` a56ddaa67, `ticket/1037-chembl-canonical` b2acd1fc6, `ticket/1038-replay-clock` 5cf67d1ec, `ticket/1039-grant-wording` e45c62595, `ticket/1040-empty-device-name` 86913a36c, `ticket/1041-label-holder` a26af3f26, `ticket/1043-trial-row-stop-sites` f81eee037, `ticket/1065-biomarker-not-rows` 0620c3894, `ticket/1067-fda-drug-safety-communications` bef10dd75, `ticket/1082-label-history-reads-more-labels` db304e9f1, `ticket/1086-drug-search-by-mechanism` eb1273aef, `ticket/1087-stale-source-other-names` 8beaba573, `ticket/1088-fda-potential-safety-signals-source` 460df3f08, `ticket/1118-teach-efficient-biomcp-reads-and-recovery` f57d366f8, `ticket/1120-disease-id-says-retired-record-or-gene-entry` 2686e30a5, `ticket/1150-drugsfda-document-lists-and-purpose` af9ec3711, `ticket/1153-search-large-trial-documents` 7cac19fef, `ticket/1164-compact-mcp-continuations-keep-offsets` d876386d2, `ticket/1167-gtr-genes-conditions-and-versioned-url` 4b4736a4e, `ticket/1177-local-mcp-replies-carry-text` 6c9fe302d, `ticket/1179-serve-http-start-errors` eac187ea8, `ticket/1187-linux-release-tests-in-landing-gate` 9e676fe2b, `ticket/1189-release-gate-tests-in-landing-gate` 8849bcde4, `ticket/1260-document-source-and-entity-design-process` b07c68bb5, `ticket/1263-fable-high-quality-and-test-review` f4b710d0f, `ticket/1354-gtr-get-unversioned-accession` a1265ef03, `ticket/1355-civic-map-combination-and-negative-statements` de35322a3, `ticket/1357-drug-label-argument-rules` 73f72fd2a, `ticket/1359-agent-reply-polish-1-0` c6d85f852, `ticket/1359-agent-reply-polish-1-0-review` 46dceb28c, `ticket/1365-cli-input-and-error-polish` d4bf14082, `ticket/1377-copy-date-in-every-reply` 850d1662a, `ticket/1378-changed-proof-selector-build-dir` 1ecc12c89, `ticket/1379-installer-checks-banner-before-replace` 5bef5dc43, `ticket/1382-mappers-account-for-remaining-sources` ec4ad4a66, `ticket/1384-handoff-check-runs-workspace-lint` 21f156f53, `ticket/1385-stress-list-matches-platform` 6a4d156b6, `ticket/1386-calamine-advisory-upgrade` d992a400d, `ticket/1387-approvals-generic-name-match` 60e98e714, `ticket/1388-label-history-refusal-names-missing-selectors` f16925550, `ticket/1389-label-excerpt-paging-next-call` 1d5f59156, `ticket/1390-suspect-search-too-broad-is-not-absent` 49a226c43, `ticket/1409-drug-exact-name-beats-higher-scored-salt` 4b24594ce, `ticket/1410-antibody-names-partial-mychem-failed` 1af9ce14b, `ticket/1416-replies-not-complete-when-part-unasked` 3764ac976, `ticket/1418-small-release-fixes` a443011e8, `ticket/1420-one-drug-name-resolver` b13a1670a, `ticket/1422-label-choice-clinical-review` f7e38dd21, `ticket/1424-sweep-stale-needs-settled-ways` 51f8aa0a7, `ticket/1427-gene-rule-remaining-commands` b28eeed5c, `ticket/1431-drug-answer-same-under-load` 6912ae114

**biomcp-redux: checked out in a kept worktree (29)**

- `1.1` e294559252 (2026-11-11) : Record where saved-work code lives
- `proof/lane-a-merged` b3815ab04a (2026-11-07) : Merge remote-tracking branch 'origin/ticket/0741-drug-card-keeps-offic
- `release/1.0` 54151cf95e (2026-11-04) : Refresh release qualification tooling while preserving product inputs
- `release/2026-11-09-final-qualification` 3271fac52e (2026-11-09) ticket 2026: Add idea 0790-cover-background-refresh-freshness-rechecks-agai
- `ticket/0294-history-append-preparation` 2f0f512425 (2026-11-09) ticket 0294: Record the publication-candidate ancestry packet
- `ticket/0401-docs-b` 5f5d63e08d (2026-12-03) ticket 0401: Collect help-example results per worker instead of through a shared lo
- `ticket/0401-refresh-docs-site` abef628c30 (2026-12-04) ticket 0401: Merge remote-tracking branch 'origin/ticket/1400-biodata-reference-on-
- `ticket/1028-gene-set-enrichment` 168d20e7d2 (2026-11-17) ticket 1028: Record the passing gate for 1028
- `ticket/1353-disease-validity-descendant-curations` dcdc388c24 (2026-12-02) ticket 1353: Assert verified MONDO scope and unresolved alias fallback
- `ticket/1356-typed-mcp-catalog-size` 3cde2e7f1e (2026-12-02) ticket 1356: Record the measured typed catalog after the route fix
- `ticket/1362-reader-upgrade-guide-and-readme-front` ffc95f359f (2026-12-02) ticket 1362: Name required values in upgrade rows for article pdf and FAERS serious
- `ticket/1363-help-and-skill-polish-1-0` 32f2f8a85f (2026-12-02) ticket 1363: Merge remote-tracking branch 'origin/main' into ticket/1363-help-and-s
- `ticket/1368-drug-label-friction-after-regrade` 65d4d4c058 (2026-12-02) ticket 1368: Make replay checks explain their failures
- `ticket/1375-combined-results-share-a-revision` a9e416cd1e (2026-12-02) ticket 1375: Say PMA rows are still returned when release dates differ
- `ticket/1376-currency-check-on-every-current-route` 872beb3dff (2026-12-02) ticket 1376: Cover the retired Monarch association page through typed MCP
- `ticket/1400-biodata-reference-on-docs-site` 902b17d067 (2026-12-04) ticket 1400: Keep BioData field tables readable at phone width
- `ticket/1406-how-to-use-the-mcp` 8fc8c49c82 (2026-12-08) ticket 1406: Match the failed status wording to the status rules
- `ticket/1411-pubmed-search-survives-odd-synonyms` 09cf2968c1 (2026-12-08) ticket 1411: Merge remote-tracking branch 'origin/main' into ticket/1411-pubmed-sea
- `ticket/1414-label-section-checks-other-labels` 968505bb79 (2026-12-08) ticket 1414: Merge remote-tracking branch 'origin/main' into ticket/1414-label-sect
- `ticket/1417-ids-and-names-in-other-forms` 1216dc74f8 (2026-12-09) ticket 1417: Merge origin/main into ticket/1417-ids-and-names-in-other-forms
- `ticket/1419-help-examples-use-saved-replies` 271370946c (2026-12-08) ticket 1419: Record the Complex Portal HuMAP URL in the saved help replies as a rev
- `ticket/1421-one-gene-name-rule` dfe9942f62 (2026-12-08) ticket 1421: Take the UniProt match text from the symbol it gave
- `ticket/1423-article-pmcid-without-pmid` e02045c8c8 (2026-12-08) ticket 1423: Merge remote-tracking branch 'origin/main' into ticket/1423-article-pm
- `ticket/1425-docs-launch-fixes` b0125917d8 (2026-12-08) ticket 1425: Keep the reviewed request-key digest entry for the history scan
- `ticket/1426-drug-names-never-usage-errors` b739b91e88 (2026-12-08) ticket 1426: Format the typed-search caller ratchet
- `ticket/1428-brand-product-listings-in-get-drug` 09cfd5a6fc (2026-12-09) ticket 1428: Expect exact product-line reasons, and note the 1428 review in the res
- `ticket/1429-gtr-sync-default-time-limit` 8cba81db63 (2026-12-09) ticket 1429: Merge remote-tracking branch 'origin/main' into ticket/1429-gtr-sync-d
- `ticket/1430-same-question-notices` bdb6f77079 (2026-12-09) ticket 1430: Merge remote-tracking branch 'origin/main' into ticket/1430-same-quest
- `work/0401-docs-c` a7a80212b0 (2026-12-03) ticket 0401: Describe today's reply changes in the docs: FAERS suspect cap, trial I

**biomcp-redux: main (1)**

- `main` 5be130bd52 (2026-12-09) : Add the Relay gate settings

**biomcp-redux: open ticket, tip on origin (1)**

- `pm/1400` 0bb77ec005 (2026-12-03) ticket 1400: File 1400 for a generated BioData reference on the docs site

**biomcp-redux: pm landing branch (pm-owned) (10)**

- `pm/landing/30dc4f2a-46de-4fc3-8721-bb29017fa137` 69c55092c8 (2026-10-27) ticket 8721: Apply accepted 0368 b2c76b843df962c3174b57ea4cf70adf6571ea74
- `pm/landing/3ad709dd-a36b-4fd6-be21-0c6d5ff522bb` 15e776613d (2026-11-28) : 1223-purple-book-search-biosimilar-names
- `pm/landing/41a91404-c4b6-4a61-9bf2-daaddc54d7e5` 9bd2ba58ab (2026-10-27) : Preserve numeric exponent expectations in merged fixtures
- `pm/landing/635e85e5-4655-421e-b147-970e5ce66179` 6b0e980672 (2026-10-27) ticket 4655: Apply accepted 0350 ef4547881a4aca2c811a84f207f6820a215176fa
- `pm/landing/7335fac2-bc17-4afd-99f9-2100a9d254a8` 4caeb661f9 (2026-10-28) : Apply accepted 0407 5ecdbe8d5cd91e4da2ced65adac41bf77225b597
- `pm/landing/c510e166-e889-47a1-b952-67d4a624ede5` 87bfb61d69 (2026-10-27) : Apply accepted 0385 335b6c4e54841a96fe4156f18d760ec0001c913b
- `pm/landing/d0ea22dc-99ea-466f-ba49-c897c5497ecd` b9a42eeb56 (2026-10-27) : Apply accepted 0369 ada0b190019c5e52c67a390c252260590a90e268
- `pm/landing/da4cde2d-17e1-4fd8-b13d-6c438f49fe3c` 84eafb6e1c (2026-10-27) : Apply accepted 0378 6a73afa171c89f45478008acd05bcd76be074fdf
- `pm/landing/e2469295-ee28-4792-bcb2-890711bee403` 555fb36a44 (2026-10-30) ticket 4792: Apply accepted 0511 25e49bc07229449a28f2c47f50ebedf046514ea4
- `pm/landing/eb478e16-2760-4251-a5c3-d144f048a60a` 659dd42dd4 (2026-10-27) ticket 2760: Apply accepted 0368 b2c76b843df962c3174b57ea4cf70adf6571ea74

**biomcp-redux: pm landing branch (pm-owned), NOT on origin (1)**

- `pm/landing/c2798fba-a1f4-4bc3-85a0-b0db0e187d86` b0e23a1fb0 (2026-10-30) : Merge remote-tracking branch 'origin/main' into pm/landing/c2798fba-a1

The "UNPUSHED, ticket landed" branches (140 free in core, plus 14 more checked out in kept worktrees, 7 in hosting, 6 in code-mode) are ticket and review branches whose work reached main as a squash commit. Their individual commits are on no remote. Rule (b) forbids deleting them, correctly. If the team does not want pre-squash history, they are all deletable; if it does, push them to an archive namespace first. This is the single largest remaining pile.

The four "UNPUSHED, no landed ticket" branches in core are old (October and early November): `archive/2026-11-09/0789-accepted-657569166` (3 local-only commits, tip "Scope peer closure checks to the owning bundle target"), `archive/2026-11-09/0791-accepted-22cff14e4` (2, "Observe cancellation only for the admitted hosted refresh"), `proof/native-skillflows-prepared` (1, a merge commit) and `slice-article` (2, "Revise the article slice design after review"). Tickets 0789 and 0791 are complete; my number matcher read the date in the name instead of the ticket. One pm landing branch, `pm/landing/c2798fba-...`, has one local-only merge commit from 2026-10-30.

## Proposed remote branches to delete (for the PM to decide; nothing was deleted)

Rule: the ticket is landed or withdrawn, or the tip is an ancestor of main. Open tickets, `main`, `1.1` and `release/1.0` are excluded. 122 in all. Full table: `/tmp/claude-1000/s/524781310522/scratchpad/assess/hygiene-remote-branches.tsv`.

**biomcp-redux: 110 safe to delete**

| remote branch | tip | last commit | reason |
|---|---|---|---|
| `archive/0788-postfix-investigation` | f1b366c5fc | 2026-11-10 | ticket 0788 complete |
| `evidence/1278-pre-split-dc0a1d199` | dc0a1d1991 | 2026-12-02 | ticket 1278 complete |
| `evidence/1311-help-expectations-replay` | d63c4b028d | 2026-12-01 | ticket 1311 complete |
| `evidence/1311-help-expectations-stack` | 142016fad1 | 2026-12-01 | ticket 1311 complete |
| `evidence/1351-pre-split-8e7cbe015` | 8e7cbe015b | 2026-12-01 | ticket 1351 complete |
| `experiment/1391-biodata-hour` | 64da3820ce | 2026-12-03 | ticket 1391 withdrawn |
| `fix/trial-reference-27c43260` | 81daf5a0f4 | 2026-11-10 | tip is ancestor of main |
| `integration/hosted-source-0690` | 76b744f0f1 | 2026-11-06 | ticket 0690 complete |
| `investigation/0788-observe-article-20261110` | 0c7835ff09 | 2026-11-10 | ticket 0788 complete |
| `land/0419-0504` | f03a2d408d | 2026-10-30 | ticket 0419 complete |
| `land/0419-0504-0505-gate` | d97e918607 | 2026-10-30 | ticket 0419 complete |
| `land/0419-0504-0505-integration` | 332738c6be | 2026-10-30 | ticket 0419 complete |
| `land/0419-0504-repair` | 6d098b8b20 | 2026-10-30 | ticket 0419 complete |
| `land/0421-0424` | 892087de9c | 2026-10-31 | ticket 0421 complete |
| `land/0455-0498-0499` | 3e551fa79c | 2026-10-30 | ticket 0455 complete |
| `land/0456-0495-0501` | dcfe9bce27 | 2026-10-30 | ticket 0456 complete |
| `land/0457-0512` | 8f1e5add08 | 2026-10-30 | ticket 0457 complete |
| `land/0484-0485` | 1c88c10cb2 | 2026-10-30 | ticket 0484 complete |
| `land/0495-0501` | 56f5937af6 | 2026-10-30 | ticket 0495 complete |
| `land/0496-0509` | 305cf337c4 | 2026-10-30 | ticket 0496 complete |
| `land/0502-0506-0507` | 69038b2304 | 2026-10-30 | ticket 0502 complete |
| `land/0503-0510-0511` | 88d4799265 | 2026-10-30 | ticket 0503 complete |
| `land/0510-0511` | 555fb36a44 | 2026-10-30 | ticket 0510 complete |
| `land/1403-1404` | 8107ccc3e2 | 2026-12-04 | tip is ancestor of main |
| `measure/0344-before-timings` | f3a6ff44bc | 2026-10-27 | ticket 0344 complete |
| `planning/channel-access-outcome-20261110` | 0b175ea973 | 2026-11-10 | tip is ancestor of main |
| `pm/dec01-review-resume` | a84776d551 | 2026-12-02 | tip is ancestor of main |
| `proof/0212-review-red` | cf2c992717 | 2026-10-25 | ticket 0212 complete |
| `proof/0344-routine-check-build-cost` | 69a64e28fb | 2026-10-27 | ticket 0344 complete |
| `proof/0347-security-screening-gate-and-release` | 966298b47b | 2026-10-27 | ticket 0347 complete |
| `proof/0350-byte-only-output-budgets` | ef4547881a | 2026-10-27 | ticket 0350 complete |
| `proof/0352-mcp-config-stable-path` | 2e8b963e3b | 2026-10-27 | ticket 0352 complete |
| `proof/0353-http-mcp-protocol-versions` | 95c485a8ca | 2026-10-27 | ticket 0353 complete |
| `proof/0355-cbioportal-sync-rejected` | af36ea6371 | 2026-10-27 | ticket 0355 complete |
| `proof/0356-mcp-refusal-reasons` | be1dd1d5e6 | 2026-10-27 | ticket 0356 complete |
| `proof/0358-mcp-output-schemas` | 7d3b5f4b03 | 2026-10-27 | ticket 0358 complete |
| `proof/0359-schema-formats-and-descriptions` | 7f3cf0aa33 | 2026-10-27 | ticket 0359 complete |
| `proof/0365-variant-normalize-grch37` | 41c85c7ce8 | 2026-10-27 | ticket 0365 complete |
| `proof/0367-drugsfda-item-shape` | 29e890817d | 2026-10-27 | ticket 0367 complete |
| `proof/0368-hgnc-health-reachability` | b2c76b843d | 2026-10-27 | ticket 0368 complete |
| `proof/0369-worked-howtos` | ada0b19001 | 2026-10-27 | ticket 0369 complete |
| `proof/0370-final-stage-1bb` | 8e0353ccd3 | 2026-11-05 | ticket 0370 complete |
| `proof/0373-bad-values-red` | 508deb9be0 | 2026-10-28 | ticket 0373 complete |
| `proof/0373-padded-reference-red` | 649217ee7a | 2026-10-28 | ticket 0373 complete |
| `proof/0376-store-readers` | ddec3ed796 | 2026-10-27 | ticket 0376 complete |
| `proof/0377-booked-core-worker-default` | 7d98a3dc3b | 2026-10-27 | ticket 0377 complete |
| `proof/0378-variant-transcript-hgvs` | 6a73afa171 | 2026-10-27 | ticket 0378 complete |
| `proof/0384-plain-cli-build` | c12a68e0e7 | 2026-10-27 | ticket 0384 complete |
| `proof/0385-runner-root-headroom` | 335b6c4e54 | 2026-10-27 | ticket 0385 complete |
| `proof/0388-0370-historybinding` | 64cc8900a5 | 2026-10-28 | ticket 0388 complete |
| `proof/0388-shared-history-scan-failure` | 25138f26fe | 2026-10-28 | ticket 0388 complete |
| `proof/0400-next-command-controls` | 34d218f1fd | 2026-10-28 | ticket 0400 complete |
| `proof/0456-0495-0501-gate` | 94795c6cd2 | 2026-10-30 | ticket 0456 complete |
| `proof/0461-mariposa-proof` | 3efad9462c | 2026-10-29 | ticket 0461 complete |
| `proof/0470-proof-base` | c556d845cc | 2026-10-29 | ticket 0470 complete |
| `proof/0471-literature-red` | 1a1122191a | 2026-10-29 | ticket 0471 complete |
| `proof/0472-0481-fixture-repair` | df2b4cba96 | 2026-10-29 | ticket 0472 complete |
| `proof/0472-gwas-native-window` | b51989a853 | 2026-10-29 | ticket 0472 complete |
| `proof/0472-gwas-output-contract` | 4d2fb0a29b | 2026-10-30 | ticket 0472 complete |
| `proof/0472-public-invocations` | 8a8780132b | 2026-10-30 | ticket 0472 complete |
| `proof/0502-0506-0507-gate` | 70861be078 | 2026-10-30 | ticket 0502 complete |
| `proof/0677-baseline` | eb55aa063d | 2026-11-05 | ticket 0677 complete |
| `proof/0682-current-main` | 6bebde2063 | 2026-11-05 | ticket 0682 complete |
| `proof/0691-edge-join-red` | b0e57b4fa1 | 2026-11-06 | ticket 0691 complete |
| `proof/0691-pool-red` | 8fcf921b45 | 2026-11-06 | ticket 0691 complete |
| `proof/0691-pool-red-cache` | f26340cfeb | 2026-11-06 | ticket 0691 complete |
| `proof/0691-pool-red-final` | c8dc44748b | 2026-11-06 | ticket 0691 complete |
| `proof/0691-source-failure-red` | 4d3e90de8e | 2026-11-06 | ticket 0691 complete |
| `proof/0691-with-0727` | af09b981f4 | 2026-11-06 | ticket 0691 complete |
| `proof/0710-study-flags-red` | d002aeedda | 2026-11-06 | ticket 0710 complete |
| `proof/0748-old-code` | 389a30d346 | 2026-11-07 | ticket 0748 complete |
| `proof/0748-old-code-2` | 19c67c0b5c | 2026-11-07 | ticket 0748 complete |
| `proof/0774-missing-filtered-discovery` | 9426fe7599 | 2026-11-09 | ticket 0774 complete |
| `proof/0788-label-exact-tier` | cf40f6c0c0 | 2026-11-10 | ticket 0788 complete |
| `proof/core-land-1369` | d2d6fa2f6e | 2026-12-02 | ticket 1369 complete |
| `repair/0471-routine-pdf-witness` | 7da66146da | 2026-10-30 | ticket 0471 complete |
| `repair/0471-warm-payload` | 5174767702 | 2026-10-30 | ticket 0471 complete |
| `repair/next-0471-gtr` | c6f18af127 | 2026-10-29 | ticket 0471 complete |
| `retain/0455-0498-0499-0500-gate-candidate` | 314e6c7ce1 | 2026-10-30 | ticket 0455 complete |
| `retain/0455-0498-0499-0500-prepared` | 7b3ecf2941 | 2026-10-30 | ticket 0455 complete |
| `retain/0455-0498-0499-landing-candidate` | b23339c4d6 | 2026-10-30 | ticket 0455 complete |
| `retain/0455-faers-optional-repair` | b23339c4d6 | 2026-10-30 | ticket 0455 complete |
| `ticket/0066-full-installed-smoke` | 4f2e13b07c | 2026-11-05 | ticket 0066 complete |
| `ticket/0624-typed-reply-parity` | b31b9bdd86 | 2026-11-04 | ticket 0624 complete |
| `ticket/0625-compact-typed-schemas` | 0916d21f84 | 2026-11-05 | ticket 0625 complete |
| `ticket/0626-cli-typed-validation` | 8c76009298 | 2026-11-05 | ticket 0626 complete |
| `ticket/0627-typed-command-summaries` | d88989f2dc | 2026-11-04 | ticket 0627 complete |
| `ticket/0628-source-owned-get-guidance` | 23c7077154 | 2026-11-05 | ticket 0628 complete |
| `ticket/0629-typed-help-and-research` | 702315042d | 2026-11-04 | ticket 0629 complete |
| `ticket/0630-policy-owned-typed-catalog` | 85ae3d8227 | 2026-11-04 | ticket 0630 complete |
| `ticket/0631-strict-typed-proof` | a070ac1c9c | 2026-11-05 | ticket 0631 complete |
| `ticket/0632-pi-codemode` | 9266ff73c8 | 2026-11-05 | ticket 0632 complete |
| `ticket/0632-typed-harness-readiness` | 9a8dba2d7a | 2026-11-05 | ticket 0632 complete |
| `ticket/0660-variant-id-bridges` | acee8fb764 | 2026-11-05 | ticket 0660 complete |
| `ticket/0668-device-search` | d72b1442f7 | 2026-11-05 | ticket 0668 complete |
| `ticket/0694-tool-proofs-run-in-the-routine-gate` | 86658b9226 | 2026-11-06 | tip is ancestor of main |
| `ticket/0734-staged-artifact-scan-passes` | d89e0e78a3 | 2026-11-06 | tip is ancestor of main |
| `ticket/1102-show-reactome-release-and-distinct-genes-in-pathway-genes` | f75a0cf0e9 | 2026-11-21 | ticket 1102 complete |
| `ticket/1113-name-the-source-limit-in-gene-search-refusals` | bafa53f23b | 2026-11-21 | ticket 1113 complete |
| `ticket/1393-trials-map-to-biodata` | 6c275ff754 | 2026-12-03 | tip is ancestor of main |
| `ticket/1394-faers-maude-map-to-biodata` | 1f558c27f1 | 2026-12-03 | tip is ancestor of main |
| `ticket/1396-disease-article-on-biodata` | 184a05e090 | 2026-12-03 | tip is ancestor of main |
| `ticket/1397-drug-name-pages-must-agree` | 7fc70bdda2 | 2026-12-03 | tip is ancestor of main |
| `ticket/1398-citation-refused-edge-is-not-absent` | a65a19dbfc | 2026-12-03 | tip is ancestor of main |
| `ticket/1399-docs-review-reply-gaps` | 6a0a652aca | 2026-12-03 | tip is ancestor of main |
| `ticket/1403-label-history-find-agrees-across-phrasings` | 971d39c402 | 2026-12-04 | tip is ancestor of main |
| `ticket/1404-drug-name-widening-skips-short-codes` | 85abd7830c | 2026-12-04 | tip is ancestor of main |
| `ticket/1412-pgx-search-finds-brands-and-synonyms` | c41f2977ca | 2026-12-07 | ticket 1412 withdrawn |
| `ticket/1413-variant-search-resolves-gene-aliases` | 15ee8bb974 | 2026-12-07 | ticket 1413 withdrawn |
| `wip/0689-withdrawn-store-scrub` | 2c3e0083cb | 2026-11-06 | ticket 0689 complete |

biomcp-redux: 41 not proposed: `1.1` e29455925 (keep list); `archive/2026-11-09-release-evidence/0640-main-section-preflight-c47a070d07b8` c47a070d0 (no landed ticket and not on main (PM to judge)); `archive/2026-11-10/0807-prototype-9d13b5ea5` 9d13b5ea5 (no landed ticket and not on main (PM to judge)); `docs/site` edbd9f7ae (no landed ticket and not on main (PM to judge)); `mcp-typed-tools` f7f3f6959 (no landed ticket and not on main (PM to judge)); `pm/dec01-review-followups` cccb758a3 (no landed ticket and not on main (PM to judge)); `pm/landing/020236c3-bbde-4e84-a47a-27c421733ec7` 0532d850c (no landed ticket and not on main (PM to judge)); `pm/landing/2c392d74-97a4-4955-83d3-78e3dd6278be` e52bb3604 (no landed ticket and not on main (PM to judge)); `pm/landing/30dc4f2a-46de-4fc3-8721-bb29017fa137` 69c55092c (no landed ticket and not on main (PM to judge)); `pm/landing/3ad709dd-a36b-4fd6-be21-0c6d5ff522bb` 15e776613 (no landed ticket and not on main (PM to judge)); `pm/landing/41a91404-c4b6-4a61-9bf2-daaddc54d7e5` 9bd2ba58a (no landed ticket and not on main (PM to judge)); `pm/landing/635e85e5-4655-421e-b147-970e5ce66179` 6b0e98067 (no landed ticket and not on main (PM to judge)); `pm/landing/7335fac2-bc17-4afd-99f9-2100a9d254a8` 4caeb661f (no landed ticket and not on main (PM to judge)); `pm/landing/82fc5cac-bfc3-4a69-a09f-89ac148cd8cc` bc4c2612a (no landed ticket and not on main (PM to judge)); `pm/landing/c2798fba-a1f4-4bc3-85a0-b0db0e187d86` 6d098b8b2 (no landed ticket and not on main (PM to judge)); `pm/landing/c510e166-e889-47a1-b952-67d4a624ede5` 87bfb61d6 (no landed ticket and not on main (PM to judge)); `pm/landing/d0ea22dc-99ea-466f-ba49-c897c5497ecd` b9a42eeb5 (no landed ticket and not on main (PM to judge)); `pm/landing/da4cde2d-17e1-4fd8-b13d-6c438f49fe3c` 84eafb6e1 (no landed ticket and not on main (PM to judge)); `pm/landing/e2469295-ee28-4792-bcb2-890711bee403` 555fb36a4 (no landed ticket and not on main (PM to judge)); `pm/landing/eb478e16-2760-4251-a5c3-d144f048a60a` 659dd42dd (no landed ticket and not on main (PM to judge)); `prerequisite/profile-contract-owner` d61694f2b (no landed ticket and not on main (PM to judge)); `proof/following-batch-j22907` 8de139454 (no landed ticket and not on main (PM to judge)); `proof/lane-a-merged` b3815ab04 (no landed ticket and not on main (PM to judge)); `proof/native-skillflows-j22972` 4deee0027 (no landed ticket and not on main (PM to judge)); `release/1.0` c9bd901d5 (keep list); `release/2026-11-09-final-qualification` 3271fac52 (no landed ticket and not on main (PM to judge)); `release/2026-11-09-findings` 172751799 (no landed ticket and not on main (PM to judge)); `repair/13batch-literature` eb827588a (no landed ticket and not on main (PM to judge)); `repair/following-case-contracts` 183651a39 (no landed ticket and not on main (PM to judge)); `repair/native-row-admission` 75b029ee4 (no landed ticket and not on main (PM to judge)); `staging/brand-synonymous-batch` 5a81a0438 (no landed ticket and not on main (PM to judge)); `staging/following-batch` 80056fffc (no landed ticket and not on main (PM to judge)); `staging/next-values-batch` 69278a43f (no landed ticket and not on main (PM to judge)); `staging/source-codec-batch` 811db9b49 (no landed ticket and not on main (PM to judge)); `ticket/0294-history-append-preparation` 2f0f51242 (open ticket 0294); `ticket/0401-refresh-docs-site` 8fc8c49c8 (open ticket 0401); `ticket/1028-gene-set-enrichment` 168d20e7d (open ticket 1028); `ticket/1400-biodata-reference-on-docs-site` 902b17d06 (open ticket 1400); `ticket/1406-how-to-use-the-mcp` 8fc8c49c8 (open ticket 1406); `ticket/1419-help-examples-use-saved-replies` dc6a2054f (open ticket 1419); `ticket/1425-docs-launch-fixes` b0125917d (open ticket 1425)

**biomcp-hosting: 1 safe to delete**

| remote branch | tip | last commit | reason |
|---|---|---|---|
| `pm/landing/3c5ae8ce-c755-434b-be2b-70b1ba8a7547` | 10a6a83066 | 2026-12-04 | tip is ancestor of main |

biomcp-hosting: 9 not proposed: `1.1` ae14f28b9 (keep list); `pm/hosting-release-20261118` d20a85e8c (no landed ticket and not on main (PM to judge)); `pm/landing/2dcd89ba-c5e4-46f9-9fec-21dd8c5c76a1` 5398e029a (no landed ticket and not on main (PM to judge)); `prep/0058-repin-dryrun` 17b257ae5 (open ticket 0058); `ticket/0058-final-core-2d2dbda17` 4537a6c9a (open ticket 0058); `ticket/0058-pin-final-biomcp-one-release` 64fa071bf (open ticket 0058); `ticket/0058-prepare-domain-rollout` 2a9c6e80a (open ticket 0058); `ticket/docs-site-restart` 0a8148440 (belongs to open hosting ticket 0128); `ticket/signal-second-review` 13b283724 (no landed ticket and not on main (PM to judge))

**biomcp-code-mode-redux: 5 safe to delete**

| remote branch | tip | last commit | reason |
|---|---|---|---|
| `pm/landing/26311caa-a45d-4f75-9498-f12e9b7dfdc8` | 5ab7167e4b | 2026-11-18 | tip is ancestor of main |
| `pm/landing/291f98d6-1a97-4225-a977-6a2dd28effe8` | 0b5e9474ff | 2026-11-19 | tip is ancestor of main |
| `pm/landing/c8b910af-a555-4b9b-9edc-49e3aeafc9d7` | 8b8d1cb5fa | 2026-11-18 | tip is ancestor of main |
| `ticket/0025-fault-fix-recheck` | 3f8fa211b3 | 2026-12-03 | ticket 0025 complete |
| `wip/mcp-2` | f73920d053 | 2026-11-22 | tip is ancestor of main |

biomcp-code-mode-redux: 5 not proposed: `wip/mcp-1` 3c6335825 (no landed ticket and not on main (PM to judge)); `wip/pilot-b` f873f45cc (no landed ticket and not on main (PM to judge)); `wip/pilot-c` 71da214ec (no landed ticket and not on main (PM to judge)); `wip/rerun-1` f43c4044f (no landed ticket and not on main (PM to judge)); `wip/round-3-probe` e67c49ba7 (no landed ticket and not on main (PM to judge))

**biomcp-eval: 6 safe to delete**

| remote branch | tip | last commit | reason |
|---|---|---|---|
| `civic-key-corrections` | 56c5f05e1a | 2026-11-29 | tip is ancestor of main |
| `ticket/0022-refresh-round-keys-live` | 9d35bd7bd7 | 2026-12-02 | tip is ancestor of main |
| `ticket/0023-final-1-0-qualification-run` | 332ab1e24c | 2026-12-02 | tip is ancestor of main |
| `ticket/0023-q11-rerun` | 24247b3dcc | 2026-12-02 | tip is ancestor of main |
| `ticket/0024-share-checker-subshell-invocations` | 332ab1e24c | 2026-12-02 | tip is ancestor of main |
| `ticket/0025-confirmation-run-on-frozen-core` | de6c573028 | 2026-12-03 | tip is ancestor of main |

biomcp-eval: 0 not proposed: 

## Other machines (listed only, nothing changed)

| machine | BioMCP leftovers |
|---|---|
| m5 (`/Users/ian/workspace`) | `worktrees/`: `biomcp-0293-cold-arm64-0293 1bb97e64...` (196M, Nov 5, folder name contains a space), `biomcp-1.0` (57M, Oct 16), `biomcp-main-sdlc` (43M, Oct 9), `biomcp-redux-0802-driver-1d452` (130M, Nov 10). `jobs/`: `biomcp-redux-0294` (11G, today) and `biomcp-redux-0294-j59789` (280M, today), both from today's release-candidate runs. `t/`: six folders from tickets 0601, 0607, 0678 (Nov 4 and 5, 238M together). `tmp/`: `biomcp-oncokb-allocation-20261007`, `biomcp-qf-lagrange-issues-mkda__of`, `biomcp-redux-0436` (October, 2M together). Workspace root: nine `biomcp-NNNN-job.lock` files numbered 2073 to 2170, which are old-BioMCP ticket numbers. `experiments/`: 64 folders with biomcp in the name. `job-runs/biomcp` 9.7M, `artifacts/biomcp` 55M. Disk is 90% full with 188G free, against a 180G warning line. |
| blue | No worktrees or job folders. `repos/biomcp-redux` (287M). `docs-preview/` (1.3G, last changed Nov 4) holds a `biomcp.lock` and looks like the old docs preview server. Disk 89% full, 100G free, below its 150G warning line. |
| yellow | `jobs/biomcp-redux-0293` (52K, Nov 13; ticket 0293 is landed). `repos/biomcp` (324M) and `repos/biomcp-redux` (162M), although yellow is now database-only. `job-runs/biomcp` 1.5M. |
| gator | No worktrees or job folders. `repos/biomcp` (124M), `repos/biomcp-hosting` (8.8M), `repos/biomcp-redux` (107M). `experiments/`: `2102-biomcp-2258-final-live-replay` (339M), `2113-biomcp-2284-rebuild-attribution` (20M), `2114-biomcp-2294-primary-asset-latency` (260M). Disk 92% full, 77G free, below its 150G warning line. |

## SDLC tidiness (no changes made)

### Ticket status against reality

- **No ticket is marked open that has landed on main, and none is marked landed that has not.** All 9 open core tickets, 8 open hosting tickets and 2 open code-mode tickets have no landing commit. Of the 1,501 complete tickets, all but 8 are named by a commit on main; the 8 are explained: core 1156 to 1160 landed inside the 1154 and 1155 squash commits (their `Landed:` SHAs 6ff8a5aa8 and a2ada00dd are on main), hosting 0114 and 0115 landed inside 0113 (8d91bed), and core 0197 was a review closed by disposition.
- **"Ready" in `pm daily` mixes two meanings.** It lists core 1400, 1406, 1419, 1425 and 1432 together. `pm item 1400` says "accepted; ready for landing" (the first four are accepted and already inside `ticket/0401-refresh-docs-site`, per `sdlc/plan.md` line 12, and reach main only with 0401), while `pm item 1432` says "start the ticket". The daily screen does not tell the two apart.
- **1433 is open but in no pm list.** `pm daily` says "6 ready waiting" and lists five; 1433 (release-blocking, first in the plan's order) is the one missing from Ready, Paused and Blocked.
- **Code-mode 0025 is complete yet has a job running** (j59852, today). Code-mode 0013 and 0018 have been "Ready" since November 21 and 27.
- **Hosting 0128** (docs-site-restart-slice) is "Ready" with two job folders from November still on disk.

### Open reviews in core (`pm daily`, six records)

pm calls a review record open when it has no "accepted" line and cites a ticket that is not closed, or cites none (`repos/pm/src/screens/daily.ts:41-50`). So several are "open" for bookkeeping reasons only.

| record | findings covered? | why pm still lists it |
|---|---|---|
| `2026-11-29-quality-and-test-review.md` | Yes. All 25 findings (F1 to F25) are named by a ticket; 46 citing tickets are complete and 13 withdrawn (decision `2026-11-30-fix-every-review-finding.md`). | Not determined: the record has no "accepted" line, but the three tickets it links are complete, so by the rule it should not be listed. Bookkeeping only either way. |
| `2026-12-02-adversarial-review-1-0.md` | 8 citing tickets, all complete. | Links open tickets 0294 and 0401. Will close when the release lands. |
| `2026-12-02-cli-guidelines-review-before-1-0.md` | 2 citing tickets complete, plus decision `2026-12-02-cli-errors-keep-the-envelope-on-stdout.md`. | Links no ticket. Needs an "accepted" line. |
| `2026-12-02-docs-review-before-1-0.md` | 2 citing tickets complete; the rest rides on 0401. | Links no ticket. Needs an "accepted" line or a link to 0401. |
| `2026-12-08-adversarial-review-1-0.md` | Mostly. B1, B4, B8, S1 to S5 and S7 name complete tickets (1411, 1414 to 1418, 1430). B2 and B3 name withdrawn 1412 and 1413, which say "superseded by 1420" and "superseded by 1421", both landed. B5 is covered by 1420 (its text says so). **No ticket names B6 (what would ship is not what was qualified), B7 (hosted terms and privacy pages marked draft) or S6 (the MCP page tells hosted users to add a key the service refuses).** B7 matches hosting 0160 (landed) and plan line 13 covers the re-pin and "remove any draft language" through 1432 and hosting 0058, but nothing written ties those three findings to an owner. | Links open 0401. |
| `2026-12-08-docs-review-before-launch.md` | Its only citing ticket is 1425, accepted but still open. | Open until 1425 reaches main with 0401. |

Hosting also lists one open review (`2026-11-23-docs-writing-review.md`) and eval one (`2026-12-02-final-1-0-persona-review.md`); I did not trace their findings.

### Open ideas

Core has 17 ideas; one is due: "Support the actual GHCR opaque upload cancellation contract before reusing the credential probe" (trigger: ticket 0807 landed). Its own text says it is not a 1.0 blocker, so it needs an ending recorded, not work. Hosting, code-mode and eval have no due ideas.

### Stale lines in the plans

- **Core `sdlc/plan.md`** (116 lines, last changed today). The top section is current. Below it the file is a stack of older "current states": line 5 "Current state" is the November 12 framing; lines 18 to 28 (December 4) say core 1405 "is the 1.0 release candidate" and that hosting is pinned to it, which line 11 now contradicts (229d86bac is the candidate); lines 30 to 40 (December 3) list 1392 to 1399 and hosting 0157 as open work, all landed; lines 42 to 64 give an order for the quality-review tickets (1292, 1294, 1283, 1307, 1320, 1335, 1339, 1342, 1343, 1344), all landed. Line 15 "Asked Jarvis (m-pending)" has no message number. A reader has to know which section wins.
- **Hosting `sdlc/plan.md`** (56 lines, last changed 2026-11-23). It predates everything since: tickets 0116 to 0160 are not mentioned, including the three re-pins (0156, 0157, 0159) and the launch pages (0160). "Next release: one hosting wrapper bundle" (lines 11 to 23) describes the 0113 to 0115 batch, which landed. The Order list (lines 39 to 49) still starts with 0113, 0114, 0115 and omits open tickets 0128 and 0155. `pm daily` itself flags ticket 0011's note as older than this plan.
- **Code-mode `sdlc/plan.md`** (91 lines, last changed 2026-11-19 with ticket 0012). The Order (lines 57 to 69) stops at "Baseline" and "Later: BioMCP through MCP"; tickets 0014 to 0025, including the MCP comparison (0016), the 1.0 qualification run (0023) and the frozen-core confirmation (0025), landed after it and are not reflected.
- **Eval** has no `sdlc/plan.md` and no ticket files, only `sdlc/planning/` and `sdlc/records/`. Its ticket numbers live in code-mode, which nothing in the repo says.

## Findings, ranked

None of these blocks 1.0. They are housekeeping, but two could cause a mistake during the release session.

### SHOULD FIX BEFORE 1.0

**H1. Three findings of the December 8 adversarial review have no named owner.** B6, B7 and S6 in `sdlc/records/2026-12-08-adversarial-review-1-0.md` are named by no ticket. Proposed ticket: "Record the disposition of review findings B6, B7 and S6". What is wrong: the record's blockers B6 (ship what was qualified), B7 (draft legal pages) and S6 (hosted key instruction on the MCP page) are covered only by inference from plan line 13, hosting 0160 and 1432. Where: the review record and tickets 1432, hosting 0058 and 0160. Fixed when: each of the three is named in a ticket or in a disposition line in the record, and a reviewer can open the hosted pages and the MCP page and see the fault gone.

**H2. `pm daily` hides 1433 and mixes accepted tickets with unstarted ones.** Proposed ticket: "Make pm's daily view of the release queue match the plan". What is wrong: 1433, the first release blocker in the plan, is in no list although the pace line counts six ready tickets and five are shown; and 1400, 1406, 1419 and 1425 (accepted, waiting on 0401) sit under the same "Ready" heading as 1432 (not started). Where: `pm daily` output for core, against `sdlc/plan.md` lines 11 to 13. Fixed when: `pm daily` shows 1433 as the next work and marks the four docs tickets as accepted and waiting on 0401. This is a pm display fault, so it goes to the pm team; the BioMCP PM only needs to know not to trust that list for the release order.

**H3. Open-ticket worktrees for the docs line are behind origin.** Proposed ticket: "Refresh the 0401 and 1419 worktrees before the release session". What is wrong: `worktrees/biomcp-redux-0401` is at abef628c3 while origin's branch is at 8fc8c49c8; `biomcp-redux-1419` is at 271370946 against dc6a2054f on origin. `-0401-b` and `-0401-c` are side branches that exist only locally by name (their commits are inside a remote branch). Work started there would build on a stale docs line. Where: those four worktrees. Fixed when: `git status -sb` in each shows it level with its origin branch, or the spare ones are removed.

### AFTER 1.0

**H4. Eighteen stale checkouts block cleanup.** Proposed ticket: "Reset or remove the stale checkouts of landed tickets". What is wrong: 18 worktrees show staged changes that are only an older commit of their own branch; no tool will remove them. Where: listed above under "Shown as uncommitted"; evidence in `hyg/dirty-explained.tsv`. Fixed when: `pm clean` no longer reports them as "uncommitted changes". The cause (advancing a branch from a second checkout of the same branch) will recur unless reviewers use detached checkouts.

**H5. 168 local branches hold landed tickets' pre-squash history on one disk only (153 free, 15 checked out).** Proposed ticket: "Decide whether pre-squash ticket history is kept, then archive or delete it". What is wrong: the branches are on no remote, so they are neither safely kept nor cleaned up. Where: core 154 (14 in worktrees), hosting 8 (1 in a worktree), code-mode 6; listed above. Fixed when: `git branch` in each repo lists only main, open tickets and named keepers, and any history the team wants is on origin.

**H6. 122 remote branches of landed or withdrawn work remain on origin.** Proposed ticket: "Delete landed and withdrawn branches on origin". Where: the table above. Fixed when: `git ls-remote --heads origin` shows only main, open tickets, `1.1`, `release/1.0` and branches the PM chose to keep. Decide H5 first, because some deleted local branches now rely on these remote copies.

**H7. Plans carry superseded sections.** Proposed ticket: "Cut each plan to its current state". What is wrong and where: core plan lines 5 to 64, hosting plan lines 11 to 49, code-mode plan lines 57 to 69, as described above; eval has no plan or pointer. Fixed when: each plan names only open work and the tickets it lists as open are open in pm.

**H8. Leftovers on build machines.** Proposed ticket: "Clear BioMCP leftovers on m5, yellow, blue and gator". Where: the machine table above; blue and gator are already below their disk warning lines. Fixed when: those folders are gone or each has a named owner and reason. `jobs/biomcp-redux-0294` on m5 (11G) is today's and should stay until the release run is settled.

**H9. Stale state inside pm.** Eight lanes whose worktrees are missing (`pm lanes`), 11 local `pm/landing/*` branches in core (10 also on origin; origin holds 14, mostly from October), and six open-review records that need only an "accepted" line. Proposed ticket: "Close out stale pm lanes, landing branches and review records". Fixed when: `pm lanes` lists only live worktrees and `pm daily` lists only reviews with open findings.

### NO ACTION

- Ticket statuses agree with main for all 1,550 tickets.
- Untracked files `T` (core) and `findings.json` (code-mode) are small leftovers; the PM can delete them at will.
- One due idea (GHCR probe) is explicitly not a 1.0 item.

## Could not determine

- Whether the uncommitted eval recheck files are superseded by what is on eval's main (needs someone who knows the run).
- The purpose of `proof/lane-a-merged`, `release/2026-11-09-final-qualification`, `pm/hosting-release-20261118`, and code-mode's `wip/pilot-b`, `wip/pilot-c`, `wip/round-3-probe`; they are on origin and were kept.
- Whether hosting's and eval's open review records have every finding ticketed; I traced only core's six.
- Whether B6, B7 and S6 are in fact fixed; that needs the release build and the hosted pages, not a file read.
