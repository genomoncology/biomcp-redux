---
title: biomcp help get protein
description: "The BioMCP 1.0.0 command biomcp help get protein: Read protein
  sequences, features and source relationships."
goal: Look up the arguments, sections and examples of biomcp help get protein.
reader: A BioMCP user or agent checking one command
sidebar:
  label: help get protein
kind: reference
verified: 2026-12-03
---

`biomcp help get protein` is a command of BioMCP 1.0.0, the command-line tool and MCP server that reads biomedical data sources. It read protein sequences, features and source relationships. This page lists its arguments and reply.

The program's help describes it:

> Read protein sequences, features and source relationships.

## Usage

```text
biomcp help get protein [section]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `section` (position 1) | string | no |  |  | One section of the get command to describe. Form: help get protein SECTION; not --section. |

## Reply

The reply is one JSON object. Its schema is [`biomcp.help/7`](/reference/schemas/biomcp-help-7/), whose page lists its fields.

## Next

The [commands index](/reference/commands/) lists every command.
