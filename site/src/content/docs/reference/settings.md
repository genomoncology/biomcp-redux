---
title: Configuration settings
description: Every setting accepted in BioMCP config.json, with its value type and purpose.
goal: Look up a configuration setting.
reader: A BioMCP operator or user
kind: reference
verified: 2026-12-03
---

All top-level settings are optional. Write `allowed_hosts` inside the `http` object. [Write config.json](/getting-started/api-keys/config-file/) shows example files and how to check them.

| Setting | Value type | Purpose |
| --- | --- | --- |
| `article_access_lookup` | boolean | Look up available full text and article access information. |
| `auto_sync_max_bytes` | nonnegative integer | Largest missing [bundle](/local-data/) a first live read may download. |
| `auto_sync_retry_seconds` | positive integer | Wait between automatic download attempts after a failure. |
| `ca_bundle` | string | PEM file of extra trust certificates. See [network settings](/getting-started/api-keys/config-file/#company-networks). |
| `command_timeout_seconds` | positive integer | Overall command deadline, in seconds. |
| `disable_sources` | array of strings | Source names or supported use groups to exclude. See [source exclusions](/sources/#turn-sources-off). |
| `drug_approvals_limit` | nonnegative integer | Default page size for drug approval records, from 1 to 50. |
| `drug_label_bytes` | nonnegative integer | Total bytes allowed for drug label text in one reply. |
| `drug_search_name_limit` | positive integer | Maximum names to consider when widening a drug search. |
| `format` | `"json"`, `"md"` | Default CLI reply format. The `--format` flag overrides it. |
| `hosted_bundle_recheck_seconds` | positive integer | Check for a missing hosted bundle at this interval. |
| `hosted_bundle_refresh` | boolean | Enable scheduled bundle refreshes on a hosted server. |
| `hosted_bundle_refresh_interval_seconds` | positive integer | Override each hosted bundle's scheduled refresh interval. |
| `hosted_max_use` | `"restricted"`, `"commercial"`, `"academic"` | Highest reviewed source use category admitted in hosted mode. |
| `http_max_calls` | positive integer | Maximum concurrent HTTP calls. |
| `http_max_connections` | positive integer | Maximum concurrent HTTP connections. |
| `http.allowed_hosts` | array of strings | Host header allowlist inside the `http` object. See [HTTP setup](/getting-started/remote-http/#3-listen-beyond-loopback). |
| `keys` | object | Source keys by configured provider name. Use [key set](/reference/commands/key-set/) to write them. |
| `mcp_catalog` | `"full"`, `"compact"` | Advertise the full or compact tool catalog in typed mode. |
| `mcp_max_calls` | positive integer | Maximum calls executing concurrently over stdio. |
| `mcp_queue_max_calls` | nonnegative integer | Maximum queued stdio calls. |
| `mcp_queue_wait_seconds` | nonnegative integer | How long a queued stdio call may wait. |
| `mcp_reply_form` | `"once"`, `"both"`, `"structured-only"`, `"text-only"` | Where the MCP response carries its JSON reply. See [MCP reply form](/reference/mcp-server/#mcp-reply-form). |
| `mcp_skills` | boolean | Expose the BioMCP skill through MCP discovery and resources. |
| `mcp_tool_mode` | `"single"`, `"typed"` | Tool catalog selection. See [MCP tool modes](/reference/mcp-server/#tool-modes). |
| `mcp_typed_definition_bytes` | positive integer | Maximum total bytes of advertised typed definitions. |
| `mcp_typed_enum_limit` | nonnegative integer | Largest choice list included inline in typed definitions. |
| `mcp_typed_output_schema` | boolean | Include output schemas in on-demand typed definitions. |
| `mcp_typed_tool_limit` | positive integer | Maximum number of typed tool definitions in the full catalog. |
| `ncbi_email` | string | Email address identifying requests to NCBI E-utilities. |
| `pdf_max_reads` | positive integer | Maximum concurrent PDF readers. |
| `pdf_memory_limit_mib` | positive integer | Memory cap for one PDF reader in MiB. |
| `pdf_slot_wait_seconds` | nonnegative integer | How long a PDF read can wait for a slot. |
| `proxy` | string | Explicit HTTP or HTTPS proxy. See [network settings](/getting-started/api-keys/config-file/#company-networks). |
| `reply_cache_max_bytes` | nonnegative integer | Byte budget for cached replies. |
| `source_data_max_age_days` | nonnegative integer | Maximum publisher-data age used by the store. |
| `source_pacing` | object | Source-specific limits for request rate, keyed rate and concurrent requests. |
| `sync_timeout_seconds` | positive integer | Time budget for a bundle sync, in seconds. |
| `transcript_fit_seconds` | positive integer | Per-request budget for VariantValidator transcript fitting, in seconds. |
