---
title: biomcp help get trial
description: "The BioMCP 1.0.0 command biomcp help get trial: Read trial groups
  and public documents."
goal: Look up the arguments, sections and examples of biomcp help get trial.
reader: A BioMCP user or agent checking one command
sidebar:
  label: help get trial
kind: reference
verified: 2026-12-03
---

Get clinical trial details. Sources: ctgov, nci.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset; --section-limit and --section-offset are the same options.

## Usage

```text
biomcp help get trial [section]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `section` (position 1) | string | no |  |  | One section of the get command to describe.<br />Form: help get trial SECTION; not --section. |

## Reply

The reply is one JSON object. Its schema is [`biomcp.help/7`](/reference/schemas/biomcp-help-7/), whose page lists its fields.

## Next

The [commands index](/reference/commands/) lists every command.
