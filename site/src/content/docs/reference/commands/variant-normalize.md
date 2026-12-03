---
title: biomcp variant normalize
description: "The BioMCP 1.0.0 command biomcp variant normalize: Sends an HGVS
  variant name to the ClinGen Allele Registry, Mutalyzer or VariantValidator to
  check and normalize it."
goal: Look up the arguments, sections and examples of biomcp variant normalize.
reader: A BioMCP user or agent checking one command
sidebar:
  label: variant normalize
kind: reference
verified: 2026-12-03
---

`biomcp variant normalize` is a command of BioMCP 1.0.0, the command-line tool and MCP server that reads biomedical data sources. It sends an HGVS variant name to the ClinGen Allele Registry, Mutalyzer or VariantValidator to check and normalize it. This page lists its arguments, examples and reply.

The program's help describes it:

> Normalize reference-qualified genetic variant HGVS. Sources: car, mutalyzer, variantvalidator.
> Listed choices accept any letter case; replies use their listed spelling.
> Options apply to every listed source unless their description restricts them.
> Paging: --limit and --offset.

## Usage

```text
biomcp variant normalize [OPTIONS]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--build` | string | no |  | `GRCh37`, `GRCh38` | Caller assembly; required when VariantValidator is selected. Value form: string; example: --build GRCh38. |
| `--hgvs` | string | yes |  |  | Reference-qualified HGVS, or chromosome genomic HGVS with an explicit build for CAR. Checked for reference and syntax only; no full HGVS parser. After a reference mismatch, VariantValidator names the gene's transcripts where the base fits. Value form: string; example: --hgvs 'NM_004333.4:c.1799T&gt;A'. |
| `--limit` | integer | no | min 1, max 50 |  | Source mapping rows per service, with typed continuation for remaining rows. Value form: integer; example: --limit 10. |
| `--offset` | integer | no | min 0 |  | Source mapping rows to skip per service. Value form: integer; example: --offset 0. |
| `--source` | string | yes |  | `car`, `mutalyzer`, `variantvalidator`, `all` | Explicit service; all preserves independent results without consensus. Value form: string; example: --source mutalyzer. |

## Sources

`--source` picks the source to ask: [car](/sources/clingen-allele-registry/), [mutalyzer](/sources/mutalyzer/), [variantvalidator](/sources/variantvalidator/).

## Examples

The program's help gives these examples.

```sh
biomcp variant normalize --source mutalyzer --hgvs 'NM_004333.4:c.1799T>A'
```

```sh
biomcp variant normalize --source variantvalidator \
  --hgvs 'NM_004333.4:c.1799T>A' --build GRCh38
```

## Reply

The reply is one JSON object. Its schema is [`biomcp.variant-normalization/9`](/reference/schemas/biomcp-variant-normalization-9/), whose page lists its fields.

## Next

The [variant guide](/user-guide/variant/) shows every variant command at work. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
