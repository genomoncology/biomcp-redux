---
title: biomcp help get drug
description: The BioMCP 1.0.0 command biomcp help get drug
goal: Look up the arguments, sections and examples of biomcp help get drug.
reader: A BioMCP user or agent checking one command
sidebar:
  label: help get drug
kind: reference
verified: 2026-12-03
---

`biomcp help get drug` is a command of BioMCP 1.0.0, the command-line tool and MCP server that reads biomedical data sources. This page lists its arguments and reply.

The program's help describes it:

>

## Usage

```text
biomcp help get drug [section]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `section` (position 1) | string | no |  |  | One section of the get command to describe. Form: help get drug SECTION; not --section. |

## Reply

The reply is one JSON object. Its schema is [`biomcp.help/7`](/reference/schemas/biomcp-help-7/), whose page lists its fields.

## Next

The [commands index](/reference/commands/) lists every command.
