# Plan: finish BioMCP 1.0 through the remaining product issues

This plan covers milestone 5: a useful and accurate CLI/MCP interface, bounded and maintainable source handling, validated hosted operation, and an honestly qualified 1.0 release. Ticket state and lane ownership live in pm. The execution order and collision groups are in [build-plan.md](planning/build-plan.md); the [findings register](records/2026-11-10-product-review.md) records the reviewed snapshot and evidence, and the [test playbook](planning/remaining-issues-playbook.md) gives reproducible checks.

## Current state

Ian made agent tooling the content of 1.0, parked publication and the AWS rollout, and put one PM in charge. See [milestones 7 and 8](planning/milestones.md) for the release outcomes. On November 12 Ian set the bar for 1.0 at efficient tools and all eleven personas at A- or better, judged by a top-model review of each persona's run. Beating curl is outside that bar. [1.0 release decision](decisions/2026-11-12-1-0-is-done-when-tools-are-efficient-and-personas-reach-a-minus.md)

## Now: fix every finding of the quality and test review (milestone 10)

Ian, 2026-11-30: "Go ahead and fix everything" ([decision](decisions/2026-11-30-fix-every-review-finding.md)). Every finding of the [quality and test review](records/2026-11-29-quality-and-test-review.md) has a ticket, 1264 to 1321; tickets sharing files or a pattern were merged (2026-11-30), so 44 remain open. The blocking findings come first, in the review's rank order. Developers run in parallel where their files don't collide; reviews start as each developer finishes; accepted tickets land together in batches (`pm ticket land NNNN MMMM ...`), and a failed batch is split in half.

Waves by shared areas (pm keeps status; `Depends on` lines carry the hard orderings):

1. Blockers on separate areas: 1264 ClinVar ID, 1265 stop-gain, 1266 exact condition, 1267 upper-case drug names, 1268 DDInter partner, 1269 ClinGen section, 1270 DOI via Europe PMC, 1275 sync budget and first-read causes; with them 1272 device recall and 1273 failed lookup over not-found.
2. Blockers that share code with wave 1: 1271 obsolete IDs after 1266 (trial condition), 1274 variant step build after 1264 (variant routes).
3. Separate areas, as lanes free: 1276, 1279 to 1282, 1284, 1285, 1288, 1291, 1293, 1296 to 1298, 1302, 1303, 1308, 1312, 1316. Drug-route tickets (1276, 1286, 1290, 1295, 1304) follow 1267; article tickets (1287, 1299) follow 1270.
4. Built on earlier fixes: 1278 census floors and status check, 1283 variant sources, 1292 CIViC routes, 1294 search assembly, 1307, 1311 test trust, 1315 reach cases, 1320; 1323 hosted server refreshes its stored bundles after 1275, then 1324 stored-copy age check.
5. Splits last, so they don't collide with fixes: 1309 files and functions at their limits.

F14's clinical question and the record's other clinical questions wait for a clinical reviewer. No limit is raised to fit a fix.

How this queue checks and lands work (coordinator, 2026-11-30):

- The batch landing gate is the only full gate, and it runs the docs check. Developers and reviewers run focused checks only: format, lint on the changed crates (or the workspace lint when one crate alone reports another crate's feature-gated code), and the affected cases, including proof the fix fails on the old code. The same focused job also runs the cheap structural checks before a reviewer accepts or a developer reports: `make ratchets` (file and function size limits), `make changed-schema-release-check` and `make docs-check`, because a file over its size limit once failed a whole batch.
- Batches are as large as the accepted work: every ticket accepted while a gate runs goes into the next batch. A failed batch is split in half, and the ticket that broke it goes back to its developer. A ticket whose change spans many routes lands alone or after the others.
- Nothing is pushed to main while a batch gate runs; planning edits go in right after a batch lands.
- Once a batch gate is queued it is frozen: work accepted later goes in the next batch, because restarting a queued gate sends it to the back of the queue.
- Batch gates get the landing machine's cores first, booked explicitly at 10 cores: the last gates' final wait was always for memory, so fewer cores would slow every gate and save little. Developer and review jobs name no machine and let the job scheduler place them, beside gates included; a job is pinned to a machine only when it truly needs that machine. Until the job scheduler holds memory and cores for a queued gate, any developer, review or fixer job queued while a batch gate waits goes to Blue, so the gate gets the M5's memory first: today's gates waited 11, 31, 35 and 25+ minutes for memory taken by jobs queued after them.

## Immediate priority

The November 17 persona work starts with whether the actor does the job the persona asked it to do. The bench's **1.0 persona baseline** ticket owns the matched BioMCP and code-mode runs, the frozen scoring inputs and the independent PM or SOL evidence review. Factory runs the batches, Bot keeps each run's calls, outputs, usage and leak checks, and evals holds cases, checks, batches and pins. Diagnostic runs can test an explanation while the scored baseline stays pinned.

Use the answer, command and reply to find the cause before filing a fix. Put a confirmed gap in the owning tool, reply or guidance. Record what the change should improve, replay the saved reply where possible, and retest the persona case that showed the problem. [Name the gnomAD no-record result](tickets/1047-name-gnomad-no-record.md) is one example. Bring affected cases back into the matched comparison after the changes land. This continues [Ian's November 10 direction](decisions/2026-11-10-prioritize-remaining-product-issues.md) to put product issues ahead of release timing and AWS publication. Sections 4 and 5 retain the rollout and publication steps.

## 1. Correct results and retained state

Preserve uncertainty in threshold totals; require complete evidence before expanding drug identities; keep incomplete stored observations from becoming current answers; and make pagination count native consumption separately from returned records. Fix the two cache behaviors previously deferred after publication. Repair shared causes at their actual owner while retaining source-specific behavior. Use controlled outside-in cases for malformed data, refusal, failed later pages and recovery.

A stored observation may remain explicitly addressable when it is incomplete, but cannot silently become the current answer for a new query. A healthy lazily paged observation need not download its entire source to be reusable. Raw transport caching has its own policy; do not conflate it with query-pool eligibility.

## 2. Correct hosting and operator behavior

Bound the freshness of cached issuer signing keys, preserve isolation between callers and test key removal with a controlled issuer. Retain useful diagnostics for each live-check attempt so intermittent failures can be investigated. Improve source-policy setup documentation without changing the open-by-default policy or removing prominent commercial-use instructions.

Review real CLI and MCP behavior with private temporary configuration and public keyless queries or synthetic fixtures. Hosted signed-in accounts, real key writes and deployment remain separately authorized actions. The local service health endpoint and upstream source probes answer different questions; provider timing failures need diagnosis, not repeated runs until green.

## 3. Review and land coherent fixes

Review each behavior change, then land compatible changes in batches with one normal gate per resulting candidate. Keep independently reproducible failing inputs and original failed reports. Add no new release framework, broad compatibility layer or generalized abstraction without a demonstrated need. Re-run only checks whose result could change after the accepted edits.

The existing source/licensing rulings, exact value and identity contracts, public command migration guide and one-source-of-truth architecture remain in force. A newly found issue gets a ticket or an explicit weighed disposition; unresolved observations get a named test rather than an invented fix.

## 4. Qualify the settled source and prepare publication

Select the next release source after accepted fixes settle. Keep earlier runtime, test-driver, package and image identities distinct. Reuse unchanged evidence where causal inputs match; refresh affected artifact, schema, platform, hosted and installed-channel checks. A new runtime change requires new runtime artifacts; a planning-only change does not justify rebuilding them.

Complete the existing ordinary rehearsal evidence verification and the three remaining manual installed checks: cleanup, the pinned 0.9 installer and the real Claude plugin. The cold AMD64 execution was emulated and must remain labelled that way. Native workflow proof is separate. Preserve the original failed mutation report, classified nonblocking survivors and failed native rehearsal packet.

After qualification and manual checks settle, refresh the history-append preparation and obtain its fresh review before assembling the publication proposal. Prepare the docs site before the cut against the selected public behavior. Avoid repeatedly preparing ancestry or previews while source inputs still change.

## 5. Validate hosting, then publish only with approval

When the rollout is the next useful step, gather the human inputs together: current AWS sign-in, confirmed PyPI Trusted Publisher settings, the concrete rollout/account setup approval and signed-audit client inputs. Do not request expiring device codes while review work is still in front of the rollout. The two signed client sessions and genuine expired token must be ready before starting an approved deployment whose validation depends on them.

Refresh AWS/account/task/image guards immediately before approved writes. Deploy the exact reviewed image mapping with immutable tags and the false-Docker guard; do not rebuild during deployment. Complete the live signed audit, client/capacity checks and source assessment under the existing AWS-first ruling. New source scope is Ian's decision.

For publication, prepare one local merge with current public main as first parent and the approved final candidate as second, preserving old history and tags. After explicit approval, push only the `v1.0.0` tag on that merge. Its ordinary workflow qualifies, publishes, checks public-channel installs and promotes. Fast-forward public main only after success; failure leaves public main untouched. Land the prepared docs and publish the site in that release session under the relevant approval. The history-append ticket owns this sequence. There is no promised release date.

## After 1.0

Ian's direction of 2026-10-29 (relayed in m14819): BioMCP becomes the data and control plane for precision-medicine context for agents. It reaches FHIR servers and OMOP databases through adapters that turn their replies into BioData values, with no ORM and no hand-written API client. FHIR search and FHIRPath become BioMCP getters, and OHDSI's queries become BioMCP commands. None of this changes 1.0.

- BioData types only the small values: time with precision, decimal, unit, quantity, coded value, identifier, record key, source and loss (BioData's ruling of 2026-10-30, m15631). Record shapes, FHIR and OMOP adapters, SQL on FHIR views and query logic live in BioMCP, because FHIR R4 to R6 and OMOP 5.3 to 5.4 all stay live.
- FHIR commands: search and get patient with sections, search observation, condition, medication and encounter, get report, each planned from the server's capability statement with fixed fallbacks and echoed requests, and a sync command that fills an offline store through bulk export.
- OMOP commands: concept search and hierarchy, concept set resolution, person search and profile, Phenotype Library cohorts, counts and attrition, characteristics, incidence, and database summary and quality, running OHDSI's declarative artifacts (Circe, SqlRender, QueryLibrary, Achilles, DataQualityDashboard) natively in Rust, with OHDSI tools only as reference answers in tests.
- Open questions for planning: cohort counts break get study's promise to calculate no frequencies; real databases need a minimum cell count (OHDSI's default is 5); and whether linking a FHIR library counts as running another tool.
- BioData's experiments 507 and 508 tested shared clinical records and found that they failed across backends; planning starts from 508's record findings (encounter kind, observation stay, microbiology shape, medication kind).
- Licensed data stays private: GENIE, UMLS, TCGA, JAX-CKB and all other licensed material live only in private repositories, private experiments or our machines, and public ISCN tests share nothing with the ISCN book's examples.
