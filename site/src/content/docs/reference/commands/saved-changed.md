---
title: biomcp saved changed
description: "The BioMCP 1.0.0 command biomcp saved changed: Re-read each saved
  search from its source, at most once an hour, and report the IDs it gained,
  lost or changed since its last check."
goal: Look up the arguments, sections and examples of biomcp saved changed.
reader: A BioMCP user or agent checking one command
sidebar:
  label: saved changed
kind: reference
verified: 2026-12-03
---

`biomcp saved changed` is a command of BioMCP 1.0.0, the command-line tool and MCP server that reads biomedical data sources. It re-read each saved search from its source, at most once an hour, and report the IDs it gained, lost or changed since its last check. This page lists its arguments, examples and reply.

The program's help describes it:

> Re-read each saved search from its source, at most once an hour, and report the IDs it gained, lost or changed since its last check.

## Usage

```text
biomcp saved changed [OPTIONS]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `NAME` | string | no |  |  | Saved search name; without it, every saved search. |

## Examples

The program's help gives this example.

```sh
biomcp saved changed melanoma-trials
```

## Reply

The reply is one JSON object. Its schema is [`biomcp.saved/1`](/reference/schemas/biomcp-saved-1/), whose page lists its fields.

## Next

The [commands index](/reference/commands/) lists every command.
