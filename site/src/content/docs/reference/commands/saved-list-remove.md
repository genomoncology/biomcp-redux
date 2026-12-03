---
title: biomcp saved list remove
description: "The BioMCP 1.0.0 command biomcp saved list remove: Remove items
  with these IDs from a list."
goal: Look up the arguments, sections and examples of biomcp saved list remove.
reader: A BioMCP user or agent checking one command
sidebar:
  label: saved list remove
kind: reference
verified: 2026-12-03
---

`biomcp saved list remove` is a command of BioMCP 1.0.0, the command-line tool and MCP server that reads biomedical data sources. It remove items with these IDs from a list. This page lists its arguments, examples and reply.

The program's help describes it:

> Remove items with these IDs from a list.

## Usage

```text
biomcp saved list remove [OPTIONS]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--entity` | string | no |  |  | Entity of the saved item. |
| `--source` | string | no |  |  | Source of the saved item. Use default for items saved without a source. |
| `ID` | string | yes |  |  | IDs to remove. |
| `NAME` | string | yes |  |  | List name. |

## Examples

The program's help gives this example.

```sh
biomcp saved list remove braf-genes BRAF
```

## Reply

The reply is one JSON object. Its schema is [`biomcp.saved/1`](/reference/schemas/biomcp-saved-1/), whose page lists its fields.

## Next

The [commands index](/reference/commands/) lists every command.
