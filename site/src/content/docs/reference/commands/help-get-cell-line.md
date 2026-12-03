---
title: biomcp help get cell-line
description: "The BioMCP 1.0.0 command biomcp help get cell-line: Read source
  cell line assay counts."
goal: Look up the arguments, sections and examples of biomcp help get cell-line.
reader: A BioMCP user or agent checking one command
sidebar:
  label: help get cell-line
kind: reference
verified: 2026-12-03
---

`biomcp help get cell-line` is a command of BioMCP 1.0.0, the command-line tool and MCP server that reads biomedical data sources. It read source cell line assay counts. This page lists its arguments and reply.

The program's help describes it:

> Read source cell line assay counts.

## Usage

```text
biomcp help get cell-line [section]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `section` (position 1) | string | no |  |  | One section of the get command to describe. Form: help get cell-line SECTION; not --section. |

## Reply

The reply is one JSON object. Its schema is [`biomcp.help/7`](/reference/schemas/biomcp-help-7/), whose page lists its fields.

## Next

The [commands index](/reference/commands/) lists every command.
