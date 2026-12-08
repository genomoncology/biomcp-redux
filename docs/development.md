# Development

Run `make schema-generate` after changing schema types. The command uses the schema contract test to check compatibility before writing the checked-in schemas. It fails unless the named generation test runs and passes.

Run `make schema-release-check` to compare the generated schemas with the recorded release baseline and check for drift. This command leaves the checked-in schemas and release baseline unchanged.

Use the shared `machine_wait` helper for wall-clock guards around test setup, readiness, I/O, process exit and cleanup. It multiplies the base duration by `BIOMCP_TEST_WAIT_MULTIPLIER` (default 2, minimum 1). Set a larger multiplier when the host is heavily shared. Poll intervals and simulated-clock advances do not set wall-clock limits. Product deadlines and the bounds used to assert them stay fixed. Start a product deadline after unrelated setup finishes and synchronize on readiness where possible.

`make stress` repeats real-time and multi-process checks offline under CPU load at 1.5 times the job's booked cores. Run it on the Linux build machine for final release so the Linux-only checks run. On macOS the runner reports each Linux-only check it skips by name. A ticket that adds or changes such a test runs only that check, for example `make stress STRESS_ARGS="--only fetch/retries"`. Use `make stress STRESS_ARGS=--list` to see the names. The first failure ends the run. Fix or delete the test, or fix the product.

`make ratchets` checks duration expressions, timeout arguments and case settings. Use `python3 scripts/check_test_waits.py --audit` to see their current source lines and classifications.

## Compare replies while restructuring

Set `BIOMCP_TRANSCRIPT_DIR` to an empty output directory when running the case runner. It records exact stdout bytes, exit codes, surfaces and arguments before assertions or JSON parsing. Without the variable, tests run normally. Keep transcript directories outside Git.

Run the same selected cases and trials at the base and head commits. Then run `python3 scripts/reply_diff.py BASE HEAD`. A difference exits nonzero and names the step and JSON pointer, or a character offset for text and formatting differences. The default report stops after twenty differences. This comparison is optional and does not run in the routine gate.

Case keys contain the relative case path and zero-based step index. Each case transcript holds its CLI and MCP executions in order. Walk pages append to that same step. MCP records the raw server stdout before parsing. Ordinary trial keys contain the trial name, an argument hash and the number of earlier identical argument lists. The launcher allocates those keys before execution. Isolated environment and checkout paths become placeholders for hashing and comparison.

The comparison normalizes build identity and declared runner paths in `scripts/reply_diff.py`. `scripts/reply_runtime.py` binds supported runtime identifiers, clocks and owned paths within their captured context and checks that their references remain consistent. Its code and calibration tests own the exact substitutions. Public source values remain significant. A new substitution needs a demonstrated runtime-only difference and a calibration test.

The comparator does not support every native exchange, HTTP or JSONL form, owned path, clock or pool representation. Unsupported forms can return differences or a tool error. Keep that result and inspect the complete records field by field. Account for all public values, ordering, omissions, errors, status, provenance and follow-up commands. Preserve the original reports and identify every accepted runtime difference and every unresolved difference. Do not mask an unknown value or describe a failed comparison as green. A zero exit does not prove that every operation was captured.

Capture covers YAML steps and trial commands whose existing consumer obtains complete stdout and status. It leaves process transport and lifecycle checks unchanged. The script lists every trial with uncaptured commands or no captured command. A structure change touching these areas must use those trials' own assertions. The architecture decision keeps this tool in its optional diagnostic role. It does not require extending capture coverage.

## Exercise installed artifacts

For focused execution, use `python3 scripts/trials.py --runner RUNNER --executable EXECUTABLE --cases CASE_ROOT EXACT_NAME`. Select the runner and executable from Cargo's `compiler-artifact` JSON records (`--message-format=json`), matching the target names `cases` (or `tools`) and `biomcp`. Keep these artifacts from the same build and pass an absolute case root. This reuses both artifacts without compiling. Omitting `--runner` builds the selected test target; omitting `--executable` builds the CLI after validating selection. `--list` does not prepare or build the CLI, but still builds a runner when `--runner` is absent. The existing default build profile is `dev`.

YAML cases use `--cases DIRECTORY`; custom tool trials use `--target tools --proofs`. Copy exact names from the matching `--list` catalog. A focused execution selecting no tests fails and names the relevant selector, including a run that `--skip` or `--ignored` leaves empty. Native case and proof runners retain their own filtered listing behavior; use listing to discover names before execution.

The release rehearsal copies all of `tests/` outside the checkout and runs the complete `cases` target against each installed executable. `BIOMCP_TEST_EXECUTABLE` selects the installed executable and `BIOMCP_TEST_FIXTURES` selects the copied tree. Every case directory registers the same Rust trials. Use ordinary feature names to select the cache publication, HTTP and AlphaGenome trials.

Reports include the YAML case count, total trial count and elapsed time. The first complete installed run measures the suite timeout; later installation channels allow `BIOMCP_SUITE_TIMEOUT_MULTIPLE` times that measurement (3 by default), because a shared runner can slow down between channels, capped at `BIOMCP_SUITE_TIMEOUT_CEILING_SECONDS` (2400 seconds by default) so a hung suite still stops, and never below `BIOMCP_SUITE_TIMEOUT_FLOOR_SECONDS` (60 seconds by default). The platform job bounds the first measurement. The installed smoke cleanup check uses `BIOMCP_INSTALLED_SMOKE_HANG_GUARD_SECONDS` (600 seconds by default) to catch hangs. Fixture path checks reject direct manifest-directory reads outside the launcher.

The separate `tools` target contains opt-in schema and assertion boundary proofs, parity validation, synthetic adapter projections, and generators. These library or tooling calls do not test the installed executable. Repository ratchets and library contracts remain separate targets. `make library-tests` runs the retained library and private boundary tests. The architecture's test-placement table records their reasons.

## Account for source fields an adapter drops

Each source adapter has a list of the source fields it does not carry, in `crates/biomcp-adapters/tests/dropped_fields/SOURCE.txt`, checked against one recorded reply. The `dropped-fields/` trials in the adapters' `mapped_refusals` test remove each field of that reply in turn and list the ones whose removal leaves the adapter's output unchanged. A new or renamed upstream field, or a field an adapter change stops carrying, fails the trial, and its message lists every `DROPPED` path; copy the paths you mean to drop into the list.

## Check live sources

`make nightly-live-check` builds the command and runs a short fixed list of real commands against live sources, one or two per source family. It takes a few minutes. It is a scheduled check and never joins a landing.

Each command runs without credentials, in a throwaway home and cache, with a pause between commands so public source limits hold. A failed command gets one second try after a wait, so one slow reply does not raise an alarm. A command that fails twice prints one line with the command and the reason, and the last line counts the failures. The script exits 1 on any failure. The scheduler mails that output to the PM, who opens a ticket.

Set `BIOMCP_HOSTED_STORE` to the hosted cache SQLite file when running `make nightly-live-check` to include the stored-copy age check. The script also accepts `--hosted-store PATH`; without either it prints that the store was not checked. It opens the store read-only and fails with the source, bundle and retrieval date of each copy past its refresh date, that is, not downloaded or confirmed unchanged by the publisher within its declared refresh period. It checks existing copies on the hosted refresh allow-list, read from the built crates, so bundles that have yet to be downloaded and sources excluded from hosted refresh are ignored. A stored copy whose retrieval date is unknown, or a store that cannot be read, fails the check. The live commands still run in their own throwaway cache.

When the checkout has the docs site's help catalog, the live check also runs every published help example live, page by page, each page in a fresh home with no keys, and prints one line per failed example naming the sources that failed. `make docs-check` runs the same examples against the saved replies in `tests/replies/help-examples/`, so a source outage cannot fail it. An example whose saved reply is missing fails docs-check with its page and command. Two kinds of example run only in the nightly live check, and docs-check prints each with its reason: an example whose failed sources all have licensed or noncommercial terms (the rule that keeps their captured replies out of the repository), and an example named with its reason in `tests/help-examples-live-only.json` because its replies could not be saved or replayed in time. After changing a published example, run `make help-examples-record`: it runs every example live, saves the replies of each page whose examples all answered, so a passing outage is never saved, leaves out replies whose terms keep them out of the repository, and trims the HGNC, GTR and EMA downloads to the rows the examples use. When every page answered it replaces the saved replies; otherwise it adds the answered pages, names the rest, and exits 1, and a rerun finishes them. Review the size of the change before committing it.

To add a command, add a row to `CHECKS` in `scripts/nightly_live_check.py`. Keep to public sources that need no key. KEGG and the LitSense licensed subset stay out; a test refuses them. Recorded cases remain the check of exact reply content.

Run `make reach-check` to replay the standing source-class cases offline. The LitSense case replays the seven retained CC BY papers from the licensed sentence subset. Native Semantic Scholar, ORCID and WHO IVD captures are held outside Git. The public repository uses synthetic positive controls for those sources.

## Measure CIViC evidence reach

Run `make civic-reach-census` to replay a fixed cohort through the CLI and check the current CIViC nightly release. The replay counts distinct source evidence IDs returned by the allele, drug and profile routes. The retained cases set the expected IDs for each sampled class, including submitted evidence and a continuation page. Accepted and submitted queries on the same profile must return their own IDs. Use `make civic-reach-census CIVIC_REACH_ARGS=--replay-only` for the offline check.

The landing reach check uses the pinned CIViC release and enforces the historical eligible count and share. Run `make civic-reach-census CIVIC_REACH_ARGS=--pinned` to run that census on its own. The live census reports the current counts and totals and fails if an eligible count falls below the same floor. An allele ID, a named therapy or a profile ID qualifies an item for the corresponding route. Compound profiles can appear in more than one feature class, and each accepted item counts once per class.

## Refresh the FDA drug safety communications list

BioMCP ships a list of FDA Drug Safety Communications so a first `--source fda-dsc` search answers at once. `scripts/fda_dsc_seed.py` remakes that list with the same reader the source uses.

## Check a change

`make landing-gate` is the check every landing runs. It stops at the first failed stage and prints each stage's time. It runs `make rights`, `audit` and `secrets`, which take seconds and need no build, then `pre-job` (`check_docs.py`, shell, format, lint and structure ratchets), workflow lint, then `make cases`, the whole outside-in CLI and MCP suite on a plain build without coverage instrumentation. Then `make changed-tool-proofs` runs the `tools --proofs` proofs the branch changed against its merge base with main, so a broken proof fails the gate. A change to product code (`crates/biomcp/src/`, `crates/biomcp-types/`, `crates/biomcp-query/`, `crates/biomcp-fetch/`, `crates/biomcp-adapters/`), the case runner or proof code (`crates/biomcp/tests/`, `crates/biomcp-test-support/`, the biomcp manifest or build script), the Makefile, the selector, or the workspace build selects every proof. Recorded replies and fixtures a proof reads, and the files the binary embeds, select the proofs that read them. Anything else selects none. `make proof` and `make full-suite` run the whole catalog.

`make full-suite` is the one command for a final release. It adds the documentation and release tool checks, the tensor proto check, the complete secret history, the library tests, the tooling proofs and the coverage report. Run it through a job before starting the release workflow. That workflow covers installed packages and other platforms. The mutation run below is a separate release step and runs nowhere else.

## Measure command coverage

`make coverage` runs `cases` against an instrumented product binary. The launcher gives every child a `bin-%m-%p.profraw` profile name. The script merges only those profiles and reports only the actual binary object through LLVM tools. The denominator contains linked product source lines and excludes generated protobuf code. Harness execution and in-process library contracts never count. `make library-tests` validates those libraries separately in the full suite.

Coverage is a report. It gates nothing, though a failed suite still fails the collection. `make unreached` displays line execution counts from the last complete collection. Raw child and harness profiles remain in the coverage target directory for diagnosis until the next collection.

## Inspect a candidate with mutation testing

The release tool manifest pins `cargo-mutants`. The mutation commands run in native jobs. They do not add a runtime dependency. Run `python3 release/mutations.py --help` for a short command list. Each command prints one summary and keeps full native logs beside its plan.

The release owner supplies the previous candidate commit and one shared Unix start time before tool installation. Installation requires a new output directory and keeps its Cargo home and tool prefix there. The output directory must belong to the current job. Add `SETUP/tool/bin` to that job's PATH before planning or running shards. Each separate job needs its own pinned tool environment. A temporary installation ends with its job and cannot supply later shards. Use that same start for `install --started START --output SETUP` and `plan --started START --previous COMMIT --output DIRECTORY`. The plan owns the deadline through `CAP_SECONDS` in the runner. Use a new output directory outside tracked source. Installation, discovery and every shard share the deadline. Queue shards together so queue wait does not consume their budget.

The first plan uses `--measure` to select `CALIBRATION_SIZE` mutants. Candidate plans use `--cost-seconds` from completed viable mutants and `--baseline-seconds` for the measured baseline overhead across their shards on the same machine, toolchain, worker settings and cases suite. The planner reserves elapsed setup time and baseline overhead before choosing the count. The planner considers changed product Rust files before the rule files in `RULE_FILES`. It records the whole inventory and every selected mutant name. Unselected mutants remain in the final unrun list. A cost drawn only from build failures cannot size a candidate run. A surviving mutant may need the whole cases suite even when other mutants fail quickly.

Run `shard --plan DIRECTORY/plan.json --index INDEX` as a separate job for each index declared with the plan's `--shards`. Each shard runs the complete `cargo test -p biomcp --test cases` target with two build and test workers. Each shard also runs its baseline. This command provides no baseline-skip option. It stops the native child process group when the shared deadline expires and keeps partial native outcomes.

Before compiling, each shard discovers its filtered scope using selected filenames and exact mutant names. It compares the complete native identities with the plan's saved inventory. A mismatch stops the shard. The pinned tool can ignore name filters for struct-field deletions, so the filename filter and this comparison both matter. Keep `inventory.json` beside `plan.json` when copying a plan to another job.

The native command selects `biomcp` in its shared Cargo arguments as well as its test-package option. The pinned tool chooses baseline packages from mutated source packages, which may have no `cases` target. The shared Cargo argument includes the owning package in both baseline and mutation phases.

Run `collect --plan DIRECTORY/plan.json` after the shard jobs finish. Attach `mutation-report.json` and the raw shard directories to the candidate. The report separates caught mutants, survivors, build failures, native timeouts and unrun mutants. It preserves native phase durations and reports the number that actually completed. Missing shards, baseline failures and tool errors fail collection. On a candidate plan, survivors, native timeouts and selected mutants that never ran fail it too; a calibration plan only measures cost and passes with them. To clear a failure, the release owner adds outside-in cases for the survivors, starting with rule modules, and runs the plan again.

The release rehearsal exposes each mutation action through `make release-mutations MUTATION_REPORT=REPORT MUTATION_ARGS='ACTION ARGUMENTS'`. Supply a job-owned stage report for each invocation. Submit each planned shard as a separate native job; after all shards finish, invoke `collect` through the same target. This entry point records the action's exit status and leaves its native logs and survivor report beside the plan.

A calibration that hits the cap before all selected mutants finish is incomplete. Do not call it a measured calibration or replace missing results with estimates from booked cores. The full cases duration may prevent the required calibration or assertion-deletion experiment from fitting the cap. The release owner must resolve that limit before running either experiment. A planted proof must use the same exact `status.rs` mutant with one owning assertion deleted and restored. Other assertions may also catch the mutant; check that premise before claiming a survivor.

## Publish an approved release

Before pushing the tag, run this from the checkout of the exact commit to be tagged:

```sh
python3 release/check_installer.py release/install.sh
```

The check fetches the installer from biomcp.org and compares it byte for byte with the file staging will copy. If they differ, it reports both SHA-256 hashes and exits with an error. Hold the tag until the site serves the matching file. The hosted release rehearsal and the tag workflow repeat the check against the actual staged file in `staged-payload`, before any channel publishes.

Ian must explicitly approve pushing a release tag. After the tag push, the workflow qualifies and stages the candidate, publishes every channel, checks installs and promotes without a manual pause. The `pypi` environment matches the existing PyPI Trusted Publisher. Other publication and promotion jobs retain `release-publication` for channel credentials and release-tag policies; neither environment adds a manual approval pause. PyPI publication follows the container push; Homebrew and installer publication follow the public release assets; MCP Registry publication follows PyPI. The final install jobs require `biomcp version` from every public channel to match the tag. After all installs pass, the workflow promotes GitHub and GHCR latest pointers. Promotion copies the attested container digest and compares every published stable release; an older release or a failed release query leaves both pointers unchanged. A failed publication can leave some channels published. Inspect the failed job before retrying; PyPI versions cannot be replaced.

The two latest updates cannot form one transaction. GHCR updates first. If the GitHub update fails, the job fails and GHCR may already point to the candidate. Inspect the public GHCR latest digest, GitHub latest version and the failed run's candidate digest before retrying. Rerun only the failed promotion job from the same run. It rechecks every published stable version before updating either pointer. If a newer stable release now exists, recover through that newer release's checked promotion job. Never roll either pointer back blindly.

Before publication, verify the existing repository and publisher settings:

- Retain the existing `pypi` and `release-publication` environments in `genomoncology/biomcp`. Only `publish-pypi` uses `pypi`; other publication and promotion jobs use `release-publication`, with no reviewers and deployment rules that admit release tags.
- Retain the existing PyPI Trusted Publisher for project `biomcp-cli`, owner `genomoncology`, repository `biomcp`, workflow `release.yml`, environment `pypi`. The workflow uses GitHub OIDC and uploads PyPI attestations. It needs no PyPI token. See [PyPI's publisher instructions](https://docs.pypi.org/trusted-publishers/adding-a-publisher/).
- Permit the repository's `GITHUB_TOKEN` to publish the public GHCR package `ghcr.io/genomoncology/biomcp` and its attestations. Link an existing package to this repository and grant it Actions access. Versioned images use both staged architectures and the attestation identifies the pushed manifest digest. See [GitHub's container attestation instructions](https://github.com/actions/attest#container-image).
- Store `HOMEBREW_TAP_TOKEN` as an environment secret with Contents read/write access only to `genomoncology/homebrew-biomcp`. Its holder must be allowed to update `main`; the job commits only `Formula/biomcp.rb`.
- Retain the public repository's `gh-pages` branch and configure Pages to serve its root at `biomcp.org`. Permit the workflow token to update that branch and request Pages builds. The installer job commits only `install.sh`; it preserves the existing site. Release assets supply the archives that the installer downloads.
- Permit MCP Registry GitHub OIDC publication for namespace `io.github.genomoncology`. The registry job installs the pinned publisher after checking its checksum and Sigstore signature, then publishes the staged `server.json`. It needs no registry token. See the [registry automation instructions](https://github.com/modelcontextprotocol/registry/blob/main/docs/modelcontextprotocol-io/github-actions.mdx).

A dispatch rehearsal uses the same job environments configured for its repository: `pypi` for PyPI and `release-publication` for the other channels and promotion. Dispatch `release.yml` from the reviewed candidate with `rehearsal=true`. Qualification, staging and staged Homebrew installs still run. The workflow summary labels unsigned rehearsal outputs. The `release-subject-checksums` artifact retains every staged file checksum, and `candidate.json` records the source commit. These records do not provide signed provenance. Public rehearsals and all release tags still require signing. Every channel job and the final promotion job run without a manual pause. Dispatch skips public install commands, so it does not prove a public installation. Every publication and channel authentication step requires a production tag push, so dispatch never uploads or changes a channel. Record the workflow revision and run URL.
