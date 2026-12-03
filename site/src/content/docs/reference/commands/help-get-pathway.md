---
title: biomcp help get pathway
description: "The BioMCP 1.0.0 command biomcp help get pathway: Read pathway
  genes and source events."
goal: Look up the arguments, sections and examples of biomcp help get pathway.
reader: A BioMCP user or agent checking one command
sidebar:
  label: help get pathway
kind: reference
verified: 2026-12-03
---

Get human pathway details. Sources: reactome, wikipathways.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset; --section-limit and --section-offset are the same options.

## Usage

```text
biomcp help get pathway [section]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `section` (position 1) | string | no |  |  | One section of the get command to describe.<br />Form: help get pathway SECTION; not --section. |

## Reply

The reply is one JSON object. Its schema is [`biomcp.help/7`](/reference/schemas/biomcp-help-7/), whose page lists its fields.

## Next

The [commands index](/reference/commands/) lists every command.
