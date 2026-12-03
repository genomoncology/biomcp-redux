---
title: biomcp pathway events
description: "The BioMCP 1.0.0 command biomcp pathway events: Lists the events,
  such as reactions, of one Reactome pathway."
goal: Look up the arguments, sections and examples of biomcp pathway events.
reader: A BioMCP user or agent checking one command
sidebar:
  label: pathway events
kind: reference
verified: 2026-12-03
---

`biomcp pathway events` is a command of BioMCP 1.0.0, the command-line tool and MCP server that reads biomedical data sources. It lists the events, such as reactions, of one Reactome pathway. This page lists its arguments, examples and reply.

The program's help describes it:

> List events within a biological pathway. Sources: reactome.
> Options apply to every listed source unless their description restricts them.
> Paging: --limit and --offset.

## Usage

```text
biomcp pathway events [OPTIONS] <id>
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--limit` | integer | no | min 1, max 200 |  | Five complete relation rows by default, at most 200. Value form: integer; example: --limit 50. |
| `--offset` | integer | no | min 0 |  | Offset within the retained selected relation. Value form: integer; example: --offset 0. |
| `--pool` | string | no |  |  | Immutable relation snapshot. Value form: string; example: --pool &lt;pool&gt; (syntax; replace the placeholder with your retained value). |
| `id` (position 1) | string | yes |  |  | Human Reactome pathway ID (R-HSA-…). Form: pathway events ID; not --id. |

## Examples

The program's help gives these examples.

```sh
biomcp pathway events R-HSA-5673001
```

```sh
biomcp pathway events R-HSA-5673001 --limit 50
```

## Reply

The reply is one JSON object. Its schema is [`biomcp.pathway-events/7`](/reference/schemas/biomcp-pathway-events-7/), whose page lists its fields.

## Next

The [pathway guide](/user-guide/pathway/) shows every pathway command at work. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
