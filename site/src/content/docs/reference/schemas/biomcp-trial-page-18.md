---
title: Reply of biomcp search trial (biomcp.trial-page/18)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp search trial: the
  fields of schema biomcp.trial-page/18."
goal: "Parse the biomcp.trial-page/18 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.trial-page/18
kind: reference
verified: 2026-12-04
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp search trial`](/reference/commands/search-trial/) replies with `schema` set to `biomcp.trial-page/18`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.trial-page/18` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_TrialPage](#reply_trialpage). `query` holds [Reply_TrialSearch](/reference/schemas/types/#reply_trialsearch), a shared type. `query` repeats the request as BioMCP read it.

### Reply_TrialPage

Registry page preserving source order and source processing time.

| Field | Type | Meaning |
| --- | --- | --- |
| `attribution` | string | Publisher attribution. |
| `condition_resolution` | [Reply_TrialConditionResolution](/reference/schemas/types/#reply_trialconditionresolution) or null | Exact condition identity and source-provided mapping, absent for literal text. Optional. |
| `gene_resolution` | [Reply_GeneResolution](/reference/schemas/types/#reply_generesolution) or null | Unresolved gene identity, without a registry request. Optional. |
| `items` | list of [Reply_TrialHeader](#reply_trialheader) | [Native](/concepts/glossary/#native) study headers in registry order. Optional. |
| `site_counts` | [Reply_TrialSiteCounts](#reply_trialsitecounts) or null | With --site-count, in place of rows: facilities in the most matched trials. Optional. |
| `source_updated` | [Reply_SourceUpdated](/reference/schemas/types/#reply_sourceupdated) or null | Registry's source processing timestamp, independently of retrieval time. Optional. |

### Other types in this reply

5 more types appear only in this reply: [Reply_CtgovTrialPhase](#reply_ctgovtrialphase), [Reply_CtgovTrialStatus](#reply_ctgovtrialstatus), [Reply_TrialHeader](#reply_trialheader), [Reply_TrialSiteCount](#reply_trialsitecount), [Reply_TrialSiteCounts](#reply_trialsitecounts). Open the list below to read their fields.

<details>
<summary>Fields of the 5 other types</summary>

### Reply_CtgovTrialPhase

ClinicalTrials.gov wire vocabulary.

Values: `EARLY_PHASE1`, `PHASE1`, `PHASE2`, `PHASE3`, `PHASE4`, `NA`.

### Reply_CtgovTrialStatus

Overall status from ClinicalTrials.gov's `overallStatus`. See &lt;https://clinicaltrials.gov/api/v2/studies/enums&gt;.

Values: `ACTIVE_NOT_RECRUITING`, `COMPLETED`, `ENROLLING_BY_INVITATION`, `NOT_YET_RECRUITING`, `RECRUITING`, `SUSPENDED`, `TERMINATED`, `WITHDRAWN`, `AVAILABLE`, `NO_LONGER_AVAILABLE`, `TEMPORARILY_NOT_AVAILABLE`, `APPROVED_FOR_MARKETING`, `WITHHELD`, `UNKNOWN`.

### Reply_TrialHeader

Small source-attributed trial discovery record.

| Field | Type | Meaning |
| --- | --- | --- |
| `acronym` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Source acronym, when registered. Optional. |
| `conditions` | [Reply_Capped_Text](/reference/schemas/types/#reply_capped_text) | Source condition names. Optional. |
| `has_results` | boolean or null | Whether the registry has posted results, absent when the row carries no flag. Optional. |
| `interventions` | [Reply_Capped_Text](/reference/schemas/types/#reply_capped_text) | Source intervention names. Optional. |
| `matched_arms` | list of [Reply_TrialArm](/reference/schemas/types/#reply_trialarm) | Registry arms linked to the intervention selected with --arms-for. Optional. |
| `nct_id` | [Reply_NctId](/reference/schemas/types/#reply_nctid) | Exact registry identity. |
| `official_title` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Source official protocol title, when registered. Optional. |
| `phases` | list of [Reply_CtgovTrialPhase](#reply_ctgovtrialphase) | Source phases; absent phases remain absent. Optional. |
| `primary_completion` | [Reply_TrialDate](/reference/schemas/types/#reply_trialdate) or null | Source primary completion date with its qualifier, when present. Optional. |
| `primary_purpose` | string or null | Registry study purpose, when --arms-for is requested and the source provides it. Optional. |
| `sponsor` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Lead sponsor as registered, absent when the row carries none. Optional. |
| `start` | [Reply_TrialDate](/reference/schemas/types/#reply_trialdate) or null | Source start date with its actual or estimated qualifier, when present. Optional. |
| `status` | [Reply_CtgovTrialStatus](#reply_ctgovtrialstatus) or null | Registry overall status, absent when missing or rejected; independent of site status. Optional. |
| `title` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Source brief title, absent when missing or rejected. Optional. |
| `updated` | [Reply_PartialDate](/reference/schemas/types/#reply_partialdate) or null | Last posted registry update, absent when missing or rejected. Optional. |
| `url` | [Reply_Text](/reference/schemas/types/#reply_text) | Publisher's canonical record URL. Optional. |
| `why_stopped` | string or null | Registry reason the trial stopped early, absent when the registry gives none. Optional. |

### Reply_TrialSiteCount

One registered facility and the number of trials read that list it.

| Field | Type | Meaning |
| --- | --- | --- |
| `city` | string or null | Site city as registered. Optional. |
| `country` | string or null | Site country as registered. Optional. |
| `facility` | string | Facility name as registered. |
| `trials` | integer (uint64) | Trials read that list this site. |

### Reply_TrialSiteCounts

Facilities counted across the matched trials read, each name exactly as the registry writes it with its city and country; different spellings of one facility stay apart.

| Field | Type | Meaning |
| --- | --- | --- |
| `facilities` | list of [Reply_TrialSiteCount](#reply_trialsitecount) | Facilities by number of trials, most first, then by name. |
| `facilities_total` | integer (uint64) | Distinct facility, city and country rows among the trials read. |
| `trials_matched` | integer (uint64) | Registry total of matched trials. |
| `trials_read` | integer (uint64) | Number of trial records read across the returned registry pages. |

</details>

## Next

[`biomcp search trial`](/reference/commands/search-trial/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
