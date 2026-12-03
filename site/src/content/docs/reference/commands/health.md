---
title: biomcp health
description: "The BioMCP 1.0.0 command biomcp health: Lists every source with
  its terms and checks that each one answers."
goal: Look up the arguments, sections and examples of biomcp health.
reader: A BioMCP user or agent checking one command
sidebar:
  label: health
kind: reference
verified: 2026-12-03
---

`biomcp health` is a command of BioMCP 1.0.0, the command-line tool and MCP server that reads biomedical data sources. It lists every source with its terms and checks that each one answers. This page lists its examples and reply.

The program's help describes it:

> Report publisher terms and bounded source reachability; at most one page for each implemented source.

## Usage

```text
biomcp health
```

## Examples

The program's help gives this example.

```sh
biomcp health --offline
```

## Reply

The reply is one JSON object. Its schema is [`biomcp.health/7`](/reference/schemas/biomcp-health-7/), whose page lists its fields.

## Next

[Data sources](/sources/) checks that sources answer and turns a use group off. The [commands index](/reference/commands/) lists every command.
