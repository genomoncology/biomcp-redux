---
title: biomcp saved delete
description: "The BioMCP 1.0.0 command biomcp saved delete: Delete a saved
  search or list and its notes, one note with --note, or everything with --all;
  reply with what was deleted."
goal: Look up the arguments, sections and examples of biomcp saved delete.
reader: A BioMCP user or agent checking one command
sidebar:
  label: saved delete
kind: reference
verified: 2026-12-03
---

`biomcp saved delete` is a command of BioMCP 1.0.0, the command-line tool and MCP server that reads biomedical data sources. It delete a saved search or list and its notes, one note with --note, or everything with --all; reply with what was deleted. This page lists its arguments, examples and reply.

The program's help describes it:

> Delete a saved search or list and its notes, one note with --note, or everything with --all; reply with what was deleted.

## Usage

```text
biomcp saved delete [OPTIONS]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--all` | boolean | no |  |  | Delete every saved search, list and note. |
| `--note` | string | no |  |  | ID of one note to delete. |
| `NAME` | string | no |  |  | Saved search or list name. |

## Examples

The program's help gives this example.

```sh
biomcp saved delete braf-genes
```

## Reply

The reply is one JSON object. Its schema is [`biomcp.saved/1`](/reference/schemas/biomcp-saved-1/), whose page lists its fields.

## Next

The [commands index](/reference/commands/) lists every command.
