---
title: biomcp author papers
description: "The BioMCP 1.0.0 command biomcp author papers: Lists the papers of
  one author record from Semantic Scholar or ORCID, a page at a time."
goal: Look up the arguments, sections and examples of biomcp author papers.
reader: A BioMCP user or agent checking one command
sidebar:
  label: author papers
kind: reference
verified: 2026-12-03
---

`biomcp author papers` is a command of BioMCP 1.0.0, the command-line tool and MCP server that reads biomedical data sources. It lists the papers of one author record from Semantic Scholar or ORCID, a page at a time. A [section word](/concepts/progressive-disclosure/) after the identifier adds one more part of the record to the reply. This page lists its arguments, sections, examples and reply.

The program's help describes it:

> List an author's research papers. Sources: orcid, semantic-scholar.
> Listed choices accept any letter case; replies use their listed spelling.
> Options apply to every listed source unless their description restricts them.
> Paging: --limit and --offset; --section-limit and --section-offset are the same options.

## Usage

```text
biomcp author papers [OPTIONS] <id> [section]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--full` | boolean | no |  |  | Legacy alias for details; normalized on construction. Value form: boolean; example: --full. |
| `--limit` | integer | no | min 1, max 25 |  | Bounded row count. Value form: integer; example: --limit 5. |
| `--offset` | integer | no | min 0 |  | Source or retained collection offset. Value form: integer; example: --offset 0. |
| `--pool` | string | no |  |  | Retained collection identity. Value form: string; example: --pool &lt;pool&gt; (syntax; replace the placeholder with your retained value). |
| `id` (position 1) | string | yes |  |  | Exact qualified source record. Form: author papers ID SECTION; not --id. |
| `section` (position 2) | string | no |  | `details` | Detailed disclosure when requested… (full rule with the sections). Form: author papers ID SECTION; not --section. |

## Sections

Detailed disclosure when requested.

| Section | Description |
| --- | --- |
| `details` | Source detailed metadata for the same paper window. |

## Examples

The program's help gives these examples.

```sh
biomcp author papers semantic-scholar:123
```

```sh
biomcp author papers semantic-scholar:123 details
```

```sh
biomcp author papers semantic-scholar:123 --full
```

## Reply

The reply is one JSON object. Its schema is one of [`biomcp.author-paper-details/7`](/reference/schemas/biomcp-author-paper-details-7/), [`biomcp.author-papers/7`](/reference/schemas/biomcp-author-papers-7/), [`biomcp.orcid-works/9`](/reference/schemas/biomcp-orcid-works-9/), whose page lists its fields.

## Next

The [author guide](/user-guide/author/) shows every author command at work. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
