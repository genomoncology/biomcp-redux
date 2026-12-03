---
title: biomcp saved export
description: "The BioMCP 1.0.0 command biomcp saved export: Export every saved
  search, list, note and kept search snapshot as typed JSON."
goal: Look up the arguments, sections and examples of biomcp saved export.
reader: A BioMCP user or agent checking one command
sidebar:
  label: saved export
kind: reference
verified: 2026-12-03
---

`biomcp saved export` is a command of BioMCP 1.0.0, the command-line tool and MCP server that reads biomedical data sources. It export every saved search, list, note and kept search snapshot as typed JSON. This page lists its examples and reply.

The program's help describes it:

> Export every saved search, list, note and kept search snapshot as typed JSON.

## Usage

```text
biomcp saved export
```

## Examples

The program's help gives this example.

```sh
biomcp saved export
```

## Reply

The reply is one JSON object. Its schema is [`biomcp.saved/1`](/reference/schemas/biomcp-saved-1/), whose page lists its fields.

## Next

The [commands index](/reference/commands/) lists every command.
