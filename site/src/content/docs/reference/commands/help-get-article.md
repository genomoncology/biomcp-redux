---
title: biomcp help get article
description: "The BioMCP 1.0.0 command biomcp help get article: Read article
  text, references, citations and files."
goal: Look up the arguments, sections and examples of biomcp help get article.
reader: A BioMCP user or agent checking one command
sidebar:
  label: help get article
kind: reference
verified: 2026-12-03
---

Get research article details. Sources: europepmc, icite, pmc-oa, pubmed, pubtator, semantic-scholar.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.

## Usage

```text
biomcp help get article [section]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `section` (position 1) | string | no |  |  | One section of the get command to describe.<br />Form: help get article SECTION; not --section. |

## Reply

The reply is one JSON object. Its schema is [`biomcp.help/7`](/reference/schemas/biomcp-help-7/), whose page lists its fields.

## Next

The [commands index](/reference/commands/) lists every command.
