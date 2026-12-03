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

`biomcp help get trial` is a command of BioMCP 1.0.0, the command-line tool and MCP server that reads biomedical data sources. It read trial groups and public documents. This page lists its arguments and reply.

The program's help describes it:

> Read trial groups and public documents.

## Usage

```text
biomcp help get trial [section]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `section` (position 1) | string | no |  |  | One section of the get command to describe. Form: help get trial SECTION; not --section. |

## Reply

The reply is one JSON object. Its schema is [`biomcp.help/7`](/reference/schemas/biomcp-help-7/), whose page lists its fields.

## Next

The [commands index](/reference/commands/) lists every command.
