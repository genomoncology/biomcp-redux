---
title: MCP server tools
description: "The three MCP tools that BioMCP 1.0.0 serves: biomcp, search and
  fetch, with their input schemas."
goal: Look up the MCP tools, their arguments and descriptions.
reader: A developer connecting an MCP client to BioMCP
kind: reference
verified: 2026-12-03
---

`biomcp serve` runs BioMCP 1.0.0, the command-line tool and MCP server that reads biomedical data sources, as an MCP server. An agent that connects asks it for its tools with `tools/list`, and it answers with 3, listed below with their arguments and the description each one sends. [Connect an agent](/getting-started/mcp-clients/) shows how to add the server to a client.

## biomcp

| Argument | Type | Required |
| --- | --- | --- |
| `args` | array of string | yes |

Annotations: `readOnlyHint` false, `destructiveHint` false, `openWorldHint` true.

Description sent to the client, with its lines wrapped at 80 characters:

```text
Run a supported BioMCP command with CLI-style arguments. Example:
{"args":["help"]}. Start with help for the command map, help <entity> for source
reads, help <command> for options, and help skill render for the agent guide.
Check the JSON reply's status, problems and next commands before using the
evidence.
```

## search

| Argument | Type | Required |
| --- | --- | --- |
| `query` | string | yes |

Annotations: `readOnlyHint` true, `destructiveHint` false, `openWorldHint` true, `idempotentHint` true.

Description sent to the client, with its lines wrapped at 80 characters:

```text
Search BioMCP source headers. Prefix a CLI entity and its arguments, or supply
article query text.
```

## fetch

| Argument | Type | Required |
| --- | --- | --- |
| `id` | string | yes |

Annotations: `readOnlyHint` true, `destructiveHint` false, `openWorldHint` true, `idempotentHint` true.

Description sent to the client, with its lines wrapped at 80 characters:

```text
Fetch a search result using its exact id. Returns the CLI record as Markdown
with source metadata.
```

## Typed entity tools

`biomcp serve --tool-mode typed` exposes 18 tools. Each [entity](/concepts/progressive-disclosure/) tool takes an `action` and an object named for that action. `single` remains the default mode.

| Tool | Actions |
| --- | --- |
| `gene` |  |
| `variant` |  |
| `disease` |  |
| `drug` |  |
| `trial` |  |
| `article` |  |
| `protein` |  |
| `pathway` |  |
| `phenotype` |  |
| `adverse_event` |  |
| `diagnostic` |  |
| `cell_line` |  |
| `study` |  |
| `saved` |  |
| `help` |  |
| `biomcp` |  |
| `search` |  |
| `fetch` |  |

The configured source restrictions apply in both modes.
