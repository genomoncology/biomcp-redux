---
title: biomcp trial document
description: "The BioMCP 1.0.0 command biomcp trial document: Downloads one
  document a trial posted on ClinicalTrials.gov, such as its protocol PDF, to a
  file you name."
goal: Look up the arguments, sections and examples of biomcp trial document.
reader: A BioMCP user or agent checking one command
sidebar:
  label: trial document
kind: reference
verified: 2026-12-03
---

`biomcp trial document` is a command of BioMCP 1.0.0, the command-line tool and MCP server that reads biomedical data sources. It downloads one document a trial posted on ClinicalTrials.gov, such as its protocol PDF, to a file you name. This page lists its arguments, examples and reply.

The program's help describes it:

> Read a trial PDF. Sources: ctgov.
> Paging: --offset = --section-offset.

## Usage

```text
biomcp trial document [OPTIONS] <input> <file>
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--find` | string | no |  |  | Find a phrase, ignoring case. Value form: string; example: race. |
| `--page-start` | integer | no | min 1 |  | First PDF page (default 1). Value form: integer; example: 301. |
| `--replace` | boolean | no |  |  | Overwrite. Value form: boolean; example: --replace. |
| `--save` | string | no |  |  | Save to a file or folder. Value form: string; example: protocol.pdf. |
| `--section-offset` | integer | no | min 0 |  | Part or hit offset from 0. Value form: integer; example: 0. |
| `input` (position 1) | string | yes |  |  | NCT ID. |
| `file` (position 2) | string | yes |  |  | Listed PDF name. |

## Examples

The program's help gives these examples.

```sh
biomcp trial document NCT04303780 SAP_001.pdf --save protocol.pdf --replace
```

```sh
biomcp trial document NCT04303780 SAP_001.pdf --save analysis.pdf --replace
```

```sh
biomcp trial document NCT05104866 SAP_001.pdf --find race
```

```sh
biomcp trial document NCT05104866 SAP_001.pdf --section-offset 0
```

```sh
biomcp trial document NCT05104866 SAP_001.pdf --page-start 301
```

## Reply

The reply is one JSON object. Its schema is one of [`biomcp.trial-document-text/1`](/reference/schemas/biomcp-trial-document-text-1/), [`biomcp.trial-document/8`](/reference/schemas/biomcp-trial-document-8/), whose page lists its fields.

## Next

The [trial guide](/user-guide/trial/) shows every trial command at work. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
