---
title: biomcp sync
description: "The BioMCP 1.0.0 command biomcp sync: Downloads a source's bundle,
  a local copy that commands read."
goal: Look up the arguments, sections and examples of biomcp sync.
reader: A BioMCP user or agent checking one command
sidebar:
  label: sync
kind: reference
verified: 2026-12-03
---

`biomcp sync` is a command of BioMCP 1.0.0, the command-line tool and MCP server that reads biomedical data sources. It downloads a source's [bundle](/local-data/), a local copy that commands read. This page lists its arguments, examples and reply.

The program's help describes it:

> Synchronize a local source bundle. Set sync_timeout_seconds in config.json to change its time limit (default 120).
> Listed choices accept any letter case; replies use their listed spelling.
> Options are local to the command and independent of source selection.

## Usage

```text
biomcp sync [OPTIONS] [bundle]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--file` | string | no |  |  | Import a manually downloaded FDA Purple Book monthly CSV. Purple Book only. Value form: string; example: --file &lt;file&gt; (syntax; replace the placeholder with your retained value). |
| `--xrefs` | boolean | no |  | `true`, `false` | Synchronize the OMIM mapping file. Orphadata only. Value form: boolean; example: --xrefs. |
| `bundle` (position 1) | string | no |  | `hgnc`, `clingen`, `gencc`, `wikipathways`, `cbioportal-studies`, `ema`, `ddinter`, `who-pq`, `gtr`, `who-ivd`, `fda-cdx`, `orphadata`, `purple-book`, `gnomad-constraint-v4.0`, `gnomad-constraint-v4.1`, `fda-safety-signals` | Local source bundle to synchronize. Form: sync BUNDLE; not --bundle. |

## Examples

The program's help gives this example.

```sh
biomcp sync hgnc
```

## Reply

The reply is one JSON object. Its schema is one of [`biomcp.sync/8`](/reference/schemas/biomcp-sync-8/), [`biomcp.wikipathways-sync/5`](/reference/schemas/biomcp-wikipathways-sync-5/), whose page lists its fields.

## Next

[Local data](/local-data/) downloads bundles and cleans the store. The [commands index](/reference/commands/) lists every command.
