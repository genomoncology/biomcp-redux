---
title: Reply envelope
description: The values a BioMCP 1.0.0 reply uses for status, source state,
  failure reason, use group, next-command kind and error code.
goal: Look up the exact values of the fields every BioMCP reply carries.
reader: A developer or agent parsing BioMCP JSON
kind: reference
verified: 2026-12-04
---

Every BioMCP 1.0.0 reply is one JSON object. Data replies carry `schema`, `status`, `query`, `result`, and `sources`. Pages can add `page`. Replies include `next` when a follow-up command is available. Errors carry `schema` `biomcp.error/5`, `status` and `error`. The values below come from the reply schemas; `biomcp schema ID` prints a full schema. [Results](/results/) explains how to read them.

## status

Overall command outcome. Values: `complete`, `partial`, `absent`, `failed`. Error replies use `usage`, `local`, `expired`.

| Status | Meaning | Exit code |
| --- | --- | --- |
| `complete` | Every source the command needed answered. | 0 |
| `partial` | The reply contains a result but some requested data was unavailable or incomplete. Read `sources` and `problems` independently. A `complete` reply can also contain problems. | 0 |
| `absent` | The sources answered and found no record for the input. | 1 |
| `failed` | No source the command needed answered. Each one failed or was skipped. | 4 |

## sources[].state

State of a source actually asked by the command. Values: `ok`, `stale`, `syncing`, `failed`, `skipped`.

| State | Meaning |
| --- | --- |
| `ok` | The source answered. |
| `stale` | The source answered from an older local copy. |
| `syncing` | The source reads a local copy that is still downloading. The reply's `next` list names the `sync` command. |
| `failed` | The source gave no answer, either because it failed when asked or because BioMCP could not ask it, as with `--offline`. The `reason` says why. |
| `skipped` | BioMCP did not ask the source, because of your settings or a missing key. The `reason` says why. |

## sources[].reason

Why a source could not supply data.

| Reason | Meaning |
| --- | --- |
| `not-found` | The requested record was not found. |
| `not-open` | The public bucket does not hold an open text record. |
| `not-pdf` | Publisher response is not a PDF. |
| `unsupported` | The local reader does not support the file or container format. |
| `too-large` | The response exceeds an explicit reader resource bound. |
| `rate-limited` | The source limited the request rate. |
| `local-quota` | The local source quota refused admission without a network request. |
| `unavailable` | The source was unavailable. |
| `tls` | Platform or configured certificate verification failed. |
| `proxy` | Connecting to or negotiating the configured proxy failed. |
| `rejected` | The source rejected the request. |
| `bad-reply` | The reply could not be used. |
| `deadline-exceeded` | The request exhausted its deadline. |
| `offline` | Network access was disabled. |
| `no-key` | A required credential was absent. |
| `disabled` | The source was disabled. |
| `syncing` | The source data was being synchronized. |
| `no-join-id` | Identity lacks the identifier required to join this source. |
| `out-of-scope` | The selected dataset does not cover this class of record. |
| `not-stated` | The source document was read but does not state the value. |

## sources[].use

Reviewed source-use category, without inferring rights in individual records. Values: `open`, `attribution`, `noncommercial`, `licensed`, `per-record`. [Data sources](/sources/) explains each group.

## problems[].code

A stable code for a rejected field value. Values: `value.unknown`, `collection.incomplete`, `identity.conflict`, `record.declined`, `filter.unsupported`. Each problem also names its `source`, `record` and `field`.

## next[].kind

Purpose of an available next command. Values: `restart`, `section`, `sort`, `page`, `fresh`, `disambiguate`, `pivot`, `sync`, `key`, `configure`. Each entry's `args` is a complete command without the leading `biomcp`.

| Kind | Meaning |
| --- | --- |
| `restart` | Runs the query again to make a new [pool](/concepts/glossary/#pool) or snapshot, for example after one expired. |
| `section` | Fetches sections this card left out. |
| `sort` | Reads the same search in another order the source supports. |
| `page` | Reads another page. |
| `fresh` | Runs the command again without the cached reply. |
| `disambiguate` | Picks one record when a name matched several. |
| `pivot` | Follows an exact link to a record of another kind, such as from a variant to its gene. |
| `sync` | Downloads a missing or stale local copy of a source. |
| `key` | Explains how to set a source key. |
| `configure` | Points at a setting or help page to fix the request, such as the proxy setting or the help for a command whose arguments were wrong. |

## error.code

Stable error codes for command usage, local failures and expired results. Values: `usage.schema`, `usage.arguments`, `usage.mcp_unavailable`, `usage.unknown_command`, `usage.retired`, `local.failure`, `pool.expired`, `usage.pool_mismatch`, `usage.too_many_pmids`, `usage.too_broad`, `usage.unsupported_filter`. [Exit codes](/reference/error-codes/) maps each status to a process exit code.
