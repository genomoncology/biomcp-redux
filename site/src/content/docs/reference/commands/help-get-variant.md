---
title: biomcp help get variant
description: "The BioMCP 1.0.0 command biomcp help get variant: Read source
  variant assertions, populations and recurrence."
goal: Look up the arguments, sections and examples of biomcp help get variant.
reader: A BioMCP user or agent checking one command
sidebar:
  label: help get variant
kind: reference
verified: 2026-12-03
---

Get genetic variants. Sources: alphagenome, car, civic, clinvar, erepo, gnomad, gwas, hotspots, mutalyzer, myvariant, oncokb, variantvalidator.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset page the named section, else the candidates; --candidate-limit and --candidate-offset page the candidates when a section is named.

## Usage

```text
biomcp help get variant [section]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `section` (position 1) | string | no |  |  | One section of the get command to describe.<br />Form: help get variant SECTION; not --section. |

## Reply

The reply is one JSON object. Its schema is [`biomcp.help/7`](/reference/schemas/biomcp-help-7/), whose page lists its fields.

## Next

The [commands index](/reference/commands/) lists every command.
