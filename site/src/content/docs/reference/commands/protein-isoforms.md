---
title: biomcp protein isoforms
description: "The BioMCP 1.0.0 command biomcp protein isoforms: Lists the
  isoforms of one protein, five at a time."
goal: Look up the arguments, sections and examples of biomcp protein isoforms.
reader: A BioMCP user or agent checking one command
sidebar:
  label: protein isoforms
kind: reference
verified: 2026-12-03
---

`biomcp protein isoforms` is a command of BioMCP 1.0.0, the command-line tool and MCP server that reads biomedical data sources. It lists the isoforms of one protein, five at a time. This page lists its arguments, examples and reply.

The program's help describes it:

> Get protein isoforms and alternative products. Sources: uniprot.
> Options apply to every listed source unless their description restricts them.
> Paging: --limit and --offset.

## Usage

```text
biomcp protein isoforms [OPTIONS] <accession>
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--limit` | integer | no | min 1, max 200 |  | Five rows by default, at most 200. Value form: integer; example: --limit 1. |
| `--offset` | integer | no | min 0 |  | Source or retained page offset. Value form: integer; example: --offset 0. |
| `--pool` | string | no |  |  | Retained collection identity. Value form: string; example: --pool &lt;pool&gt; (syntax; replace the placeholder with your retained value). |
| `accession` (position 1) | string | yes |  |  | Exact source protein sequence identity. Form: protein isoforms ACCESSION; not --accession. |

## Examples

The program's help gives these examples.

```sh
biomcp protein isoforms P00533
```

```sh
biomcp protein isoforms P00533 --limit 1
```

## Reply

The reply is one JSON object. Its schema is [`biomcp.protein-isoforms/5`](/reference/schemas/biomcp-protein-isoforms-5/), whose page lists its fields.

## Next

The [protein guide](/user-guide/protein/) shows every protein command at work. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
