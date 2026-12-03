---
title: biomcp help get disease
description: The BioMCP 1.0.0 command biomcp help get disease
goal: Look up the arguments, sections and examples of biomcp help get disease.
reader: A BioMCP user or agent checking one command
sidebar:
  label: help get disease
kind: reference
verified: 2026-12-03
---

Get disease details and source statistics. Sources: clingen, gencc, monarch, mydisease, ols, orphadata, seer.
Choices ignore case. Replies use listed spelling.
Paging: --limit and --offset; --section-limit and --section-offset are the same options.

## Usage

```text
biomcp help get disease [section]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `section` (position 1) | string | no |  |  | One section of the get command to describe.<br />Form: help get disease SECTION; not --section. |

## Reply

The reply is one JSON object. Its schema is [`biomcp.help/7`](/reference/schemas/biomcp-help-7/), whose page lists its fields.

## Next

The [commands index](/reference/commands/) lists every command.
