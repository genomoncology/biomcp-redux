# Plan: finish BioMCP 1.0 through the remaining product issues

This plan covers the remaining work for 1.0, including milestone 10: a useful and accurate CLI/MCP interface, bounded and maintainable source handling, validated hosted operation, and an honestly qualified 1.0 release. Ticket state and lane ownership live in pm. The numbered sections below give the order; the [findings register](records/2026-11-10-product-review.md) records the reviewed snapshot and evidence, and the [test playbook](planning/remaining-issues-playbook.md) gives reproducible checks.

## Current state

Ian made agent tooling the content of 1.0, parked publication and the AWS rollout, and put one PM in charge. See [milestones 7 and 8](planning/milestones.md) for the release outcomes. On November 12 Ian set the bar for 1.0 at efficient tools and all eleven personas at A- or better, judged by a top-model review of each persona's run. Beating curl is outside that bar. [1.0 release decision](decisions/2026-11-12-1-0-is-done-when-tools-are-efficient-and-personas-reach-a-minus.md)

## Current state, 2026-12-09 (paused by Ian after a passing full run)

- Main 229d86bac is the 1.0 release candidate. Full run j59735 (m5) passed `make landing-gate` and `make nightly-live-check`: the same-question sweep had 0 of 394 groups failing, 0 on the allow list and 2 unsettled. The name-resolution RCA work has all landed: 1415, 1416, 1417, 1419 (docs line), 1420–1431, plus hosting 0160.
- Docs line: ticket/0401-refresh-docs-site is at 8fc8c49c8, which includes 1400, 1406, 1419 and 1425 (all accepted). It merges main only through 1432.
- Open before release, in order: 1433 (combination names without commas, Exforge HCT), then 1432 (docs after the name rules: merge main into 0401, update pages, remove any draft language, run a fresh docs-review graded A or better, retitle the BioData pages, re-record site examples), then re-pin hosting `config/service.json` and `config/documentation.json` to the release commit and the final docs commit (hosting 0058).
- Waiting on Ian: the LICENSE holder; confirming the privacy and terms facts (effective date, entity and address, Ohio law and JAMS, age 16, support hours); the Sol persona pass (about $12–15); and one go-ahead to land the docs, tag the release (0294), re-pin and deploy hosting, and publish the site (0401).
- Asked Jarvis (m-pending) to raise the nightly-live-check booking to 6 GiB disk and 3 GiB memory for the GTR sync added by 1429.
- The beelink is not a biomcp-redux build machine; pm jobs run on m5.

## Earlier: instructions for using the MCP

Ian, 2026-12-04: "Well we are going to need instructions on how to use the MCP. Put that at the top of the list for when we pick back up." Ticket 1406 writes one page: connect (hosted and your own server), first questions, better answers, troubleshooting. It joins the docs branch (0401) before the publish go-ahead.

State on 2026-12-04, night:
- Core 1405 (same question, same answer) landed at 00269b1c4. That is the 1.0 release candidate.
- Hosting is pinned to it (0159) and has the simpler connect, account and sign-in pages (0158).
- Docs 1400 (accepted at 902b17d06) and 0401 (accepted at abef628c3, which includes 1400; landing gate j55364 passed) are parked for Ian's publish go-ahead. Small item before publishing: rename the BioData family page titles (for example "BioData: Drugs"), so site search doesn't show two pages named "Drugs".
- Waiting on Ian: a Sol persona pass on the final core (about $12–15), a hosted-service link on the docs site, and the go-ahead to deploy 0058, publish 0401 and release 0294.

Every landing runs the official `make landing-gate`, never handoff-check alone. On 2026-12-04, hand-landed batches gated with handoff-check let a broken Python MCP client check reach main (found by `pm ticket land 1405`, job j55231).

## Earlier today: build on BioData, then land everything in one batch

Ian, 2026-12-03, made building on BioData part of 1.0 ([decision](decisions/2026-12-03-biomcp-builds-on-biodata-in-1-0.md)); the [whole-project review](records/2026-12-03-adversarial-review-whole-project.md) found two more blocking bugs. Open 1.0 work: BioData 0027–0030 with core 1393–1396 (one lane per family), core fixes 1392, 1397, 1398 and 1399, the docs site (0401), then hosting 0157 and publication.

Land it to cut testing overhead, because each full gate takes about 17 minutes and the build machines are the bottleneck:

1. Developers run focused checks while working and one full handoff check at the end, not after every fix.
2. BioData 0027–0030 land as one BioData batch.
3. Core 1392–1399 land as one batch with one gate, pinned to that BioData main. 1392, 1397, 1398 and 1399 wait for it unless the BioData lanes slip by more than half a day.
4. The docs branch merges that core once and regenerates its reference pages.
5. Then one persona recheck, one stress run, and one hosting image build (0157, which includes the GTR refresh).

## Earlier: fix every finding of the quality and test review (milestone 10)

Ian approved fixing every finding of the November quality and test review for 1.0. The tickets hold the witnesses and acceptance criteria. Use `pm next --milestone 10` from a checkout of current main to see what can start. [Review](records/2026-11-29-quality-and-test-review.md) · [Decision](decisions/2026-11-30-fix-every-review-finding.md)

Order the remaining work by what users see and which fixes share files.

1. Diagnose a first gene lookup against the full HGNC download (1344). In parallel, align CIViC evidence status on drug and variant routes (1292), make the MyVariant assembly explicit and consistent (1294), and align article scope and licence responses on CLI and MCP (1343). Resume the hosted-help review (1339) and the test time-limit audit (1335). The audit must cover limits passed through command, fetch and source settings as well as direct waits.
2. Correct the status of batch gets with missing inputs (1320) and of gene-validity lookups for obsolete diseases (1342) as lanes open. Finish empty and out-of-scope replies on the variant routes (1283) after the overlapping CIViC and MyVariant work. Consolidate cache admission against the documented policy (1307).
3. Check that the cases and census detect the failures the fixes address. Raise census floors from observed reach and check inconsistent statuses (1278), measure retrieval across uncovered source families (1315), and tie help and empty-result expectations to their decisions (1311). Sequence changes to shared case-runner checks with the timing audit.
4. Split files and functions at their size limits (1309) after the behavior changes that touch them. Keep the published interfaces and existing size ceilings.

Check the review’s fourteen questions against the source APIs and the corresponding BioMCP replies. Fix demonstrated mismatches and rewrite questions that ask for information the source does not return. [Source fidelity decision](decisions/2026-12-01-review-answers-against-source-apis.md). No limit is raised to fit a fix.

How this queue checks and lands work (coordinator, 2026-11-30):

- When a ticket changes the shared Rust case runner, run `cargo clippy --locked -p biomcp --test cases --test tools -- -D warnings` at the start of its focused check on the final revision. Both binaries compile that runner. Reuse the result while those inputs are unchanged. This catches the test-code failures that reached the batch in pm jobs `j52215` and `j52280`.
- Run cheap format and structure checks first. Developers and reviewers exercise the changed behavior, including a regression witness on the old code. Keep the focused checks for affected crates, size limits, changed schemas and documentation. Each batch runs `make landing-gate` once on its merged candidate. Its stages include first-read docs, cases and changed-library checks. Full documentation checks also cover release material and run through `make docs-check`. The release suite has its own stages. [Gate implementation](../scripts/landing_gate.py)
- Before handing off, a developer or a reviewer who changed code runs `make handoff-check` in one pm job on the exact revision being handed off, after the last edit. The report names the job ID, the commit, and the case counts run and filtered out. The target runs the full local case suite, including Rust cases named by group and name that a path filter such as `/drug/` skips. A lander builds every merge before it queues the gate. This rule comes from the [analysis of failures missed before landing](records/2026-12-02-rca-focused-checks-miss-gate.md).
- Batches are as large as the accepted work: every ticket accepted while a gate runs goes into the next batch. A failed batch is split in half, and the ticket that broke it goes back to its developer. A ticket whose change spans many routes lands alone or after the others.
- Nothing is pushed to main while a batch gate runs; planning edits go in right after a batch lands.
- Once a batch gate is queued it is frozen: work accepted later goes in the next batch, because restarting a queued gate sends it to the back of the queue.
- Book 10 cores for the batch on the landing machine. The scheduler reserves capacity as soon as a landing queues and accounts for memory already in use (pm notice m42983). The installed scheduler selects only preferred machines when one is eligible. If the landing machine is busy and the secondary build machine is free, assign the next small focused check to it explicitly. Leave queued batches in place.
- Final qualification records one `make stress` job tied to the selected build. The development guide and ticket 0641 say the long stress suite runs at final release, but the landing gate, the tag workflow and the release preflight don't run it. One planned run is enough; it doesn't repeat at every landing ([adversarial review, finding 16](records/2026-12-02-adversarial-review-1-0.md)).

## Persona qualification

Once the relevant fixes land, evaluate the pinned candidate against the eleven-persona release criterion. Use matched inputs and independently graded results with the current evaluation team. The replacement code-mode benchmark and BioMCP Eval keep the comparison cases and build pins. The November 28 paired CLI run covered six personas on an earlier build. The archived benchmark's old persona keys are retired.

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
