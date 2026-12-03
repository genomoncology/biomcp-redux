---
title: biomcp help get adverse-event
description: The BioMCP 1.0.0 command biomcp help get adverse-event
goal: Look up the arguments, sections and examples of biomcp help get adverse-event.
reader: A BioMCP user or agent checking one command
sidebar:
  label: help get adverse-event
kind: reference
verified: 2026-12-03
---

`biomcp help get adverse-event` is a command of BioMCP 1.0.0, the command-line tool and MCP server that reads biomedical data sources. This page lists its arguments and reply.

The program's help describes it:

>

## Usage

```text
biomcp help get adverse-event [section]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `section` (position 1) | string | no |  |  | One section of the get command to describe. Form: help get adverse-event SECTION; not --section. |

## Reply

The reply is one JSON object. Its schema is [`biomcp.help/7`](/reference/schemas/biomcp-help-7/), whose page lists its fields.

## Next

The [commands index](/reference/commands/) lists every command.
