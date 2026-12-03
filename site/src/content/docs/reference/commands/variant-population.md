---
title: biomcp variant population
description: "The BioMCP 1.0.0 command biomcp variant population: Lists gnomAD
  population frequency details for one variant."
goal: Look up the arguments, sections and examples of biomcp variant population.
reader: A BioMCP user or agent checking one command
sidebar:
  label: variant population
kind: reference
verified: 2026-12-03
---

`biomcp variant population` is a command of BioMCP 1.0.0, the command-line tool and MCP server that reads biomedical data sources. It lists gnomAD population frequency details for one variant. This page lists its arguments, examples and reply.

The program's help describes it:

> gnomad_r4 release 4.1.0 (GRCh38). Sources: car, gnomad, mutalyzer, myvariant, variantvalidator.
> Listed choices accept any letter case; replies use their listed spelling.
> Options apply to every listed source unless their description restricts them.
> Paging: --limit and --offset.

## Usage

```text
biomcp variant population [OPTIONS] <input>
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--build` | string | no |  | `GRCh37`, `GRCh38` | Explicit source assembly when required by identity input. Value form: string; example: --build GRCh38. |
| `--detail` | boolean | no |  |  | Read source ancestry groups, preserving overlapping groups individually. Value form: boolean; example: --detail. |
| `--limit` | integer | no | min 1, max 200 |  | Maximum rows per page. Value form: integer; example: --limit 3. |
| `--offset` | integer | no | min 0 |  | Source rows to skip. Value form: integer; example: --offset 10. |
| `--resolver` | string | no |  | `car`, `mutalyzer`, `variantvalidator` | Resolver for reference-qualified input. Value form: string; example: --resolver variantvalidator. |
| `input` (position 1) | string | yes |  |  | Exact published allele identity; ambiguous candidates must first be selected. Form: variant population INPUT; not --input. |

## Examples

The program's help gives these examples.

```sh
biomcp variant population CA123643 --detail
```

```sh
biomcp variant population CA123643 --detail --offset 10
```

```sh
biomcp variant population 1-11796321-G-A --detail --limit 3
```

```sh
biomcp variant population M-3243-A-G --format md
```

```sh
biomcp variant population 7-140753336-A-T --resolver variantvalidator
```

```sh
biomcp variant population CA123643 --resolver variantvalidator --build GRCh38
```

## Reply

The reply is one JSON object. Its schema is [`biomcp.variant-population/14`](/reference/schemas/biomcp-variant-population-14/), whose page lists its fields.

## Next

The [variant guide](/user-guide/variant/) shows every variant command at work. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
