---
title: biomcp help get pgx
description: The BioMCP 1.0.0 command biomcp help get pgx
goal: Look up the arguments, sections and examples of biomcp help get pgx.
reader: A BioMCP user or agent checking one command
sidebar:
  label: help get pgx
kind: reference
verified: 2026-12-03
---

Get pharmacogenomic evidence and source sections. Sources: clinpgx, cpic.
Choices ignore case. Replies use listed spelling.
Paging: --limit and --offset; --section-limit and --section-offset are the same options.

## Usage

```text
biomcp help get pgx [section]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `section` (position 1) | string | no |  |  | One section of the get command to describe.<br />Form: help get pgx SECTION; not --section. |

## Reply

The reply is one JSON object. Its schema is [`biomcp.help/7`](/reference/schemas/biomcp-help-7/), whose page lists its fields.

## Next

The [commands index](/reference/commands/) lists every command.
