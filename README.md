# BioMCP

BioMCP retrieves biomedical evidence for cancer care and human health research. It connects genes, variants, drugs, diseases, trials, articles and other entities to their source records through a command line and the Model Context Protocol (MCP). Results retain source identities, terms, problems and next commands. BioMCP does not make treatment decisions or run bioinformatics tools.

## Install and upgrade

Install the published package with `uv tool install biomcp-cli`. Upgrade an existing installation with `uv tool upgrade biomcp-cli`. Use the package manager or verified installer that owns your installation for updates and removal. BioMCP has no self-update command.

Read the [1.0 release notes](release/notes.md) before upgrading. The [upgrade guide](sdlc/planning/upgrade.md) maps 0.9 commands to their replacements and explains retired capabilities. Confirm the installed version before using this command reference:

```sh
biomcp version
```

## Configure sources and keys

Before commercial use, [configure local source exclusions](docs/configuration.md#local-source-exclusions). See [server configuration](docs/configuration.md) for configuration files, cache and store folders, Docker storage and server settings.

Use `biomcp key set oncokb` to enter your own key at a prompt that hides input. Keys stay in the configuration folder and out of shell history. `biomcp key list` reports credential names and origins without values. Source-specific environment variables remain available; `biomcp help key oncokb` explains the supported names. A source that requires your account or license sends no request without your key. An optional key raises its source's limit; the source remains available at its public limit without it.

Use `biomcp key check ncbi` to test the configured key with its publisher. Checks are also available for `nci`, `openfda`, `alphagenome` and `semantic-scholar`. ClinicalTrials.gov (`ctgov`) requires no key.

For company networks, `ca_bundle` adds PEM certificates to platform trust and keeps verification enabled. `proxy` sets an explicit HTTP or HTTPS proxy. Otherwise BioMCP prefers `https_proxy`, `http_proxy` and `no_proxy` over `HTTPS_PROXY`, `HTTP_PROXY` and `NO_PROXY`. Use `biomcp help network ca_bundle` or `biomcp help network proxy` for details.

## Ask a question

Which source record identifies KRAS?

```sh
biomcp get gene KRAS
```

Which PubMed articles match AKT1 E17K?

```sh
biomcp search article 'AKT1 E17K'
```

Use `biomcp article text PMID` or `biomcp get article PMID text` to read the first part of an open PMC body. Use `get article PMID fulltext` for the outline and `article text PMID --part N` for a numbered part.

Which registered trials match melanoma?

```sh
biomcp search trial --condition melanoma
```

Trial and article searches expand a whole drug name to the other names stated by an existing drug source when it identifies one drug. Source notices list the names searched and count any left out. Ambiguous names stay as typed. When a lookup does not finish, the search runs on the typed term and stays complete: a notice says names were not expanded and records under the drug's other names may be missing, and the lookup's sources are listed as skipped with the reason. Use `--exact-term` to skip this expansion; the selected provider still controls its own matching and ranking.

Trial search's `--variant` searches a trial's general text and its eligibility criteria in one ClinicalTrials.gov query. A protein change (V600E) also searches its other spellings (Val600Glu, p.V600E, p.Val600Glu), and an exon deletion or insertion (exon 19 deletion) its common short forms (ex19del, 19del, del19). With `--gene`, a protein change also searches its codon (V600, V600X), which matches trials written for any change at that position; the reply names each returned trial that matched only that way. `--criteria` searches the same spellings in eligibility criteria. A source notice lists what was searched, and `--exact-term` searches the typed text alone, in general text only for `--variant`.

See [compact gene constraint batches](docs/configuration.md#compact-gene-constraint-batches) for the CLI and typed MCP forms.

These commands come from recorded cases. Live replies can change. Inspect source outcomes before interpreting a result. Follow returned next commands to page records, inspect source sections or resolve an ambiguous identity. A missing result does not establish absence.

JSON is the default output. A search with no matches has `page.total` and `page.returned` 0 and an empty `result.items` array. Use `--format md` for readable Markdown with tables and copyable next commands, or set `"format": "md"` in configuration. MCP always returns JSON. The [command reference](docs/reference/commands.md) lists every command, option and section. The [worked commands](docs/recipes.md) provide more examples. The [source and entity cautions](docs/cautions.md) explain interpretation limits.

Some sources use local bundles. A live read fetches a missing bundle itself within the read budget and `auto_sync_max_bytes` (32 MiB by default); a bundle over that size, such as GTR, offers an explicit sync command. For bundles that refresh only through explicit sync, such as FDA companion diagnostics and Orphadata, a failed first fetch adds a source notice with the cause, the size when known, and the wait before another automatic attempt; a first fetch over the size limit names no wait and offers the sync command first. Explicit sync can run immediately. Live servers return stale HGNC and ClinGen rows immediately, marked stale, while refreshing in the background. One-shot commands and `--fresh` reads wait for refresh. Other stored sources refresh only through explicit synchronization. Offline mode and replay never download. Stale stored rows remain readable with a stale marker.

## Connect an MCP client

Run `biomcp mcp-config` to print ready-to-paste stdio configuration using the installed executable's absolute path. Add that configuration to your MCP client. The client starts `biomcp serve` and calls the `biomcp` tool with CLI-style arguments for [supported MCP commands](docs/configuration.md#mcp-tools). Read-only research clients can also use `search` and `fetch`; search returns opaque result IDs for fetch.

Typed mode (`biomcp serve --tool-mode typed`) instead offers one tool per thing you look up: `gene`, `variant`, `disease`, `drug`, `trial`, `article`, `protein`, `pathway`, `phenotype`, `adverse_event`, `diagnostic`, `cell_line` and `study`, plus `biomcp`, `help`, `search`, `fetch` and `saved`, 18 tools in all; a hosted server offers `saved` only when started with `--saved-folder`. An entity tool takes `action`, such as `search`, `get` or a facet, and one object named after the action. Every search takes its text as `query` and every get takes its record ID as `id`. For example, `gene` reads BRAF with `{"action":"get","get":{"id":"BRAF"}}`, and `trial` searches with `{"action":"search","search":{"condition":"melanoma"}}`. Each tool's description gives a working search and get call. The [MCP tools table](docs/configuration.md#mcp-tools) lists every tool, its actions and an example call. Calls to the typed tool names of earlier builds fail; the [release notes](release/notes.md#typed-tool-names-for-0x-and-hosted-users) map each to its new tool and action.

For native HTTP clients, `biomcp serve --http` listens at `http://127.0.0.1:8080/mcp`. Supply an address after `--http` to select another listener. A non-loopback listener requires `--allow-host HOST` or `http.allowed_hosts` in configuration. The allowlist does not authenticate callers. Restrict listener access to trusted clients. Browser origins are refused. HTTP refuses synchronization, store cleaning, fresh requests and file saves. Ordinary stdio MCP permits explicit `sync` and `store clean` commands with the same limits as the CLI. Stdio allows new-file saves and refuses replacement. `GET /health` checks the local server and store without upstream requests.

See [hosted server configuration](docs/configuration.md#hosted-servers) for deployment, source use, caller credentials and request limits.

## Develop

The documentation check does not run the exact `uv tool install biomcp-cli` or `uv tool upgrade biomcp-cli` shell instructions.

Run `make docs-generate` after command changes and `make docs-check` to check generated documentation and execute documented examples against recordings. Run `make landing-gate` for the short landing check: formatting, lint, rights, dependency and secret checks, then the CLI and MCP cases. See [ROADMAP.md](ROADMAP.md) for scope and source availability.

`make schema-release-check` compares generated schemas with the portable snapshot named in `release/schema-baseline.json`. It enforces schema major-version compatibility and rejects missing, malformed or incomplete baselines. Release artifact checks install and exercise the produced package in an isolated environment.
