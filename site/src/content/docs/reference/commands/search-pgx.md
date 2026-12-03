---
title: biomcp search pgx
description: "The BioMCP 1.0.0 command biomcp search pgx: Finds CPIC gene-drug
  pairs for a gene."
goal: Look up the arguments, sections and examples of biomcp search pgx.
reader: A BioMCP user or agent checking one command
sidebar:
  label: search pgx
kind: reference
verified: 2026-12-03
---

`biomcp search pgx` is a command of BioMCP 1.0.0, the command-line tool and MCP server that reads biomedical data sources. It finds CPIC gene-drug pairs for a gene. This page lists its arguments, examples and reply.

The program's help describes it:

> Search CPIC pairs or ClinPGx clinical annotations. Sources: clinpgx, cpic.
> Choices ignore case. Replies use listed spelling.
> Paging: --limit and --offset.

## Usage

```text
biomcp search pgx [OPTIONS]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--cpic-level` | string | no |  |  | Exact CPIC level, including B/C. Value form: string; example: B/C; only with --source cpic. |
| `--drug` | string | no |  |  | Drug name for CPIC or ClinPGx. Value form: string; example: warfarin. |
| `--gene` | string | no |  |  | Gene symbol for CPIC pairs. Value form: string; example: DPYD; only with --source cpic. |
| `--limit` | integer | no | min 1, max 100 |  | Rows per source page. Value form: integer; example: 1. |
| `--offset` | integer | no | min 0 |  | Source offset. Value form: integer; example: 0. |
| `--source` | string | yes |  | `cpic`, `clinpgx` | Source of pairs or clinical annotations. Value form: string; example: cpic. |
| `--variant` | string | no |  |  | dbSNP rsID for ClinPGx. Value form: string; example: rs12777823; only with --source clinpgx. |

## Sources

`--source` picks the source to ask: [cpic](/sources/cpic/), [clinpgx](/sources/pharmgkb/).

## Examples

The program's help gives these examples.

```sh
biomcp search pgx --gene DPYD --source cpic
```

```sh
biomcp search pgx --gene DPYD --source cpic --limit 1 --cpic-level B/C
```

```sh
biomcp search pgx --variant rs12777823 --source clinpgx
```

```sh
biomcp search pgx --drug warfarin --source clinpgx --limit 1
```

## Reply

The reply is one JSON object. Its schema is one of [`biomcp.pgx-discovery/1`](/reference/schemas/biomcp-pgx-discovery-1/), [`biomcp.pgx-page/7`](/reference/schemas/biomcp-pgx-page-7/), whose page lists its fields.

## Next

The [pgx guide](/user-guide/pgx/) shows every pgx command at work. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
