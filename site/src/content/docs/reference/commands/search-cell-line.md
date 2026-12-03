---
title: biomcp search cell-line
description: "The BioMCP 1.0.0 command biomcp search cell-line: Finds cell lines
  by name in Cellosaurus."
goal: Look up the arguments, sections and examples of biomcp search cell-line.
reader: A BioMCP user or agent checking one command
sidebar:
  label: search cell-line
kind: reference
verified: 2026-12-03
---

`biomcp search cell-line` is a command of BioMCP 1.0.0, the command-line tool and MCP server that reads biomedical data sources. It finds cell lines by name in Cellosaurus. This page lists its arguments, examples and reply.

The program's help describes it:

> Search cell lines by name or identifier. Sources: cellosaurus.
> Options apply to every listed source unless their description restricts them.
> Paging: --limit and --offset.

## Usage

```text
biomcp search cell-line [OPTIONS] [query]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--disease` | string | no |  |  | Cellosaurus disease: NCIt name or ID, such as Melanoma or C3224 (melanoma); a name matches as a phrase, without narrower NCIt diseases. Value form: string; example: --disease Melanoma. |
| `--exclude-derived` | boolean | no |  |  | Leave out lines derived from a parent line; needs another search term. Value form: boolean; example: --exclude-derived. |
| `--gene` | string | no |  |  | Cellosaurus variation gene, as the source writes it (for example KRAS). Value form: string; example: --gene KRAS. |
| `--limit` | integer | no | min 1, max 25 |  | Source page size. Value form: integer; example: --limit 25. |
| `--mutation` | string | no |  |  | Cellosaurus variation text, as the source writes it (for example p.Gly12Asp). Value form: string; example: --mutation p.Gly12Asp. |
| `--offset` | integer | no | min 0 |  | Source start offset. Value form: integer; example: --offset 0. |
| `--protein` | string | no |  |  | Protein change, sent in the source's spelling (G12D is sent as p.Gly12Asp). Value form: string; example: --protein G12D. |
| `--species` | string | no |  |  | Cellosaurus species: NCBI Taxonomy name or ID (for example Homo sapiens or 9606). Value form: string; example: --species 'Homo sapiens'. |
| `query` (position 1) | string | no |  |  | Exact source query from the positional argument. Form: search cell-line QUERY; not --query. |

## Examples

The program's help gives these examples.

```sh
biomcp search cell-line MOLM13
```

```sh
biomcp search cell-line 'MV4;11'
```

```sh
biomcp search cell-line MOLM13 -l 5 --offset 0
```

```sh
biomcp search cell-line --species 'Homo sapiens' --disease Melanoma
```

```sh
biomcp search cell-line --species 9606 --disease 'Desmoplastic melanoma' \
  --limit 25
```

```sh
biomcp search cell-line AsPC-1 --exclude-derived
```

```sh
biomcp search cell-line --gene KRAS --protein G12D --species 9606 \
  --exclude-derived
```

```sh
biomcp search cell-line --gene KRAS --mutation p.Gly12Asp
```

## Reply

The reply is one JSON object. Its schema is one of [`biomcp.cell-line-filtered-page/2`](/reference/schemas/biomcp-cell-line-filtered-page-2/), [`biomcp.cell-line-page/8`](/reference/schemas/biomcp-cell-line-page-8/), whose page lists its fields.

## Next

The [cell-line guide](/user-guide/cell-line/) shows every cell-line command at work. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
