# Changelog

## 1.0.0

- CLI and MCP share one command grammar. Choose CLI arguments or typed MCP tools.
- JSON replies carry a schema ID, status, source outcomes and next commands. Use `--format md` for CLI Markdown.
- Searches return records from an explicit source. Follow the returned next command to continue paging.
- 0.9 command, configuration and output contracts changed. See the [release notes](release/notes.md) and [upgrade guide](docs/upgrade.md) for the migration.
- FHIR patient reading is planned for 1.1.
