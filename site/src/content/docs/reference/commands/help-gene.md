---
title: biomcp help gene
description: The BioMCP 1.0.0 command biomcp help gene
goal: Look up the arguments, sections and examples of biomcp help gene.
reader: A BioMCP user or agent checking one command
sidebar:
  label: help gene
kind: reference
verified: 2026-12-03
---

## Usage

```text
biomcp help gene [section]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `section` (position 1) | string | no |  |  | One section of the get command to describe.<br />Form: help gene SECTION; not --section. |

## Reply

The reply is one JSON object. Its schema is [`biomcp.help/7`](/reference/schemas/biomcp-help-7/), whose page lists its fields.

## Next

The [commands index](/reference/commands/) lists every command.
