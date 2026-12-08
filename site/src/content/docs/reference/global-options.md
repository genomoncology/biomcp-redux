---
title: Global options
description: "Options that every BioMCP 1.0.0 command accepts: output format,
  disabled sources, source pacing, configuration file, offline and fresh."
goal: Look up the options shared by every BioMCP command.
reader: A BioMCP user or agent
kind: reference
verified: 2026-12-08
---

Put global options before or after the command.

| Option | Value | Choices | Default | Description | Guide |
| --- | --- | --- | --- | --- | --- |
| `--format` | `<format>` | `json`, `md` | `json` | Choose JSON or Markdown output; configuration can change the default. | [Results](/results/) |
| `--disable-sources` | `<disable-sources>` | — | — | Exclude source names or source terms groups. Example: --disable-sources civic. | [Data sources](/sources/) |
| `--fields` | `<fields>` | — | — | Keep only these row fields, or dotted paths inside them, of a search or a named section. Example: --fields nct_id,title. | [Ask for less](/concepts/progressive-disclosure/#ask-for-less-or-for-several-sections) |
| `--source-pacing` | `<source_pacing>` | — | — | Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'. | [Keys and configuration](/getting-started/api-keys/) |
| `--config` | `<config>` | — | — | Read configuration from this file. Example: --config config.json. | [Keys and configuration](/getting-started/api-keys/) |
| `--offline` | `[=<offline>]` | `true`, `false` | `false` | Read local data without source requests. | [Local data](/local-data/) |
| `--fresh` | `[=<fresh>]` | `true`, `false` | `false` | Request fresh source data instead of cached replies. | [Local data](/local-data/) |
