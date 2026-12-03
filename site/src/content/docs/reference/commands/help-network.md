---
title: biomcp help network
description: "The BioMCP 1.0.0 command biomcp help network: Listed choices
  accept any letter case; replies use their listed spelling."
goal: Look up the arguments, sections and examples of biomcp help network.
reader: A BioMCP user or agent checking one command
sidebar:
  label: help network
kind: reference
verified: 2026-12-03
---

`biomcp help network` is a command of BioMCP 1.0.0, the command-line tool and MCP server that reads biomedical data sources. It listed choices accept any letter case; replies use their listed spelling. This page lists its arguments and reply.

The program's help describes it:

>
> Listed choices accept any letter case; replies use their listed spelling.

## Usage

```text
biomcp help network [setting]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `setting` (position 1) | string | no |  | `ca_bundle`, `proxy` | Network setting to describe. Form: help network SETTING; not --setting. |

## Reply

The reply is one JSON object. Its schema is [`biomcp.help/7`](/reference/schemas/biomcp-help-7/), whose page lists its fields.

## Next

[Keys and configuration](/getting-started/api-keys/) sets keys, a proxy and a certificate [bundle](/local-data/). The [commands index](/reference/commands/) lists every command.
