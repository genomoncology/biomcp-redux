---
title: biomcp article
description: "The BioMCP 1.0.0 command biomcp article: Read article text,
  references, citations and files."
goal: Look up the arguments, sections and examples of biomcp article.
reader: A BioMCP user or agent checking one command
sidebar:
  label: article
kind: reference
verified: 2026-12-03
---

`biomcp article` is a command of BioMCP 1.0.0, the command-line tool and MCP server that reads biomedical data sources. It read article text, references, citations and files. This page lists its examples and reply.

The program's help describes it:

> Read article text, references, citations and files.

## Usage

```text
biomcp article
```

## Examples

The program's help gives this example.

```sh
biomcp article supplement 28944238 MGG3-5-553-s002.xlsx
```

## Reply

The reply is one JSON object. Its schema is one of [`biomcp.article-cards/10`](/reference/schemas/biomcp-article-cards-10/), [`biomcp.article-edges/12`](/reference/schemas/biomcp-article-edges-12/), [`biomcp.article-evidence/7`](/reference/schemas/biomcp-article-evidence-7/), [`biomcp.article-pdf/7`](/reference/schemas/biomcp-article-pdf-7/), [`biomcp.article-recommendations/11`](/reference/schemas/biomcp-article-recommendations-11/), [`biomcp.article-supplement/8`](/reference/schemas/biomcp-article-supplement-8/), [`biomcp.article-text/8`](/reference/schemas/biomcp-article-text-8/), whose page lists its fields.

## Next

The [article guide](/user-guide/article/) shows every article command at work. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
