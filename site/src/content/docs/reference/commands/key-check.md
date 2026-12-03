---
title: biomcp key check
description: "The BioMCP 1.0.0 command biomcp key check: Check one configured
  key with its publisher."
goal: Look up the arguments, sections and examples of biomcp key check.
reader: A BioMCP user or agent checking one command
sidebar:
  label: key check
kind: reference
verified: 2026-12-03
---

`biomcp key check` is a command of BioMCP 1.0.0, the command-line tool and MCP server that reads biomedical data sources. It check one configured key with its publisher. This page lists its arguments, examples and reply.

The program's help describes it:

> Check one configured key with its publisher. Show whether it works and why a check failed.
> Listed choices accept any letter case; replies use their listed spelling.

## Usage

```text
biomcp key check <source>
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `source` (position 1) | string | yes |  | `ncbi`, `semantic-scholar`, `alphagenome`, `nci`, `openfda`, `ctgov` | Source to check. Form: key check SOURCE; not --source. |

## Examples

The program's help gives this example.

```sh
biomcp key check ncbi
```

## Reply

The reply is one JSON object. Its schema is [`biomcp.key-check/1`](/reference/schemas/biomcp-key-check-1/), whose page lists its fields.

## Next

[Keys and configuration](/getting-started/api-keys/) sets keys, a proxy and a certificate [bundle](/local-data/). The [commands index](/reference/commands/) lists every command.
