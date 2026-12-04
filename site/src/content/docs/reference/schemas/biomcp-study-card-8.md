---
title: Reply of biomcp get study (biomcp.study-card/8)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get study: the
  fields of schema biomcp.study-card/8."
goal: "Parse the biomcp.study-card/8 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.study-card/8
kind: reference
verified: 2026-12-04
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get study`](/reference/commands/get-study/) replies with `schema` set to `biomcp.study-card/8`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.study-card/8` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_StudyCard](#reply_studycard). `query` holds [Reply_StudyGet](/reference/schemas/types/#reply_studyget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_StudyCard

Exact card with independent live section states and catalog provenance.

| Field | Type | Meaning |
| --- | --- | --- |
| `files` | [Reply_Section_StudyFiles](#reply_section_studyfiles) or null | Requested file-reference page, with no downloaded data. Optional. |
| `mutations` | [Reply_Section_StudyMutations](#reply_section_studymutations) or null | Requested source mutation rows. Optional. |
| `profiles` | [Reply_Section_StudyProfiles](#reply_section_studyprofiles) or null | Requested molecular-profile page, absent when not requested. Optional. |
| `sample_lists` | [Reply_Section_StudySampleLists](#reply_section_studysamplelists) or null | Requested sample-list metadata page, without member IDs. Optional. |
| `samples` | [Reply_Section_StudySamples](#reply_section_studysamples) or null | Requested sample identities and types. Optional. |
| `snapshot` | [Reply_StudySnapshot](/reference/schemas/types/#reply_studysnapshot) | Catalog revision and acquisition, apart from each live section's time. |
| `source_url` | [Reply_Text](/reference/schemas/types/#reply_text) | Exact publisher study page for this checked source identity. |
| `study` | [Reply_Study](#reply_study) | [Native](/concepts/glossary/#native) card metadata, preserving all source count distinctions. |

### Other types in this reply

9 more types appear only in this reply: [Reply_Section_StudyFiles](#reply_section_studyfiles), [Reply_Section_StudyMutations](#reply_section_studymutations), [Reply_Section_StudyProfiles](#reply_section_studyprofiles), [Reply_Section_StudySampleLists](#reply_section_studysamplelists), [Reply_Section_StudySamples](#reply_section_studysamples), [Reply_Study](#reply_study), [Reply_StudyImportTime](#reply_studyimporttime), [Reply_StudyResourceCount](#reply_studyresourcecount), [Reply_StudyResourceId](#reply_studyresourceid). Open the list below to read their fields.

<details>
<summary>Fields of the 9 other types</summary>

### Reply_Section_StudyFiles

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_StudyFiles](/reference/schemas/types/#reply_studyfiles)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_Section_StudyMutations

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_StudyMutations](/reference/schemas/types/#reply_studymutations)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_Section_StudyProfiles

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_StudyProfiles](/reference/schemas/types/#reply_studyprofiles)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_Section_StudySampleLists

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_StudySampleLists](/reference/schemas/types/#reply_studysamplelists)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_Section_StudySamples

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_StudySamples](/reference/schemas/types/#reply_studysamples)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_Study

Source-specific study card metadata; no inferred denominator or gene aggregate.

| Field | Type | Meaning |
| --- | --- | --- |
| `cnaSampleCount` | integer or null | Number of samples reported for copy-number analysis from cBioPortal's `cnaSampleCount`. Optional. |
| `description` | string or null | Text describing the purpose and contents of the study. Optional. |
| `groups` | string | Access group names or codes recorded on the study card. These do not grant data reuse rights. |
| `header` | [Reply_StudyHeader](/reference/schemas/types/#reply_studyheader) | Compact study identity and publication references. |
| `importDate` | [Reply_StudyImportTime](#reply_studyimporttime) or null | Date and time when the study was imported. cBioPortal's value does not specify a timezone. Optional. |
| `patientCount` | integer or null | Number of patients when reported by cBioPortal's `patientCount`. Optional. |
| `publicStudy` | boolean | Whether the study card marks the study as publicly accessible in cBioPortal. |
| `readPermission` | boolean | Whether the study card grants read access in cBioPortal. Read access does not establish reuse rights. |
| `resourceCounts` | list of [Reply_StudyResourceCount](#reply_studyresourcecount) | Independent resource-scoped counts, never summed into study totals. Optional. |
| `sequencedSampleCount` | integer or null | Number of sequenced samples from cBioPortal's `sequencedSampleCount`. Optional. |
| `structuralVariantCount` | integer or null | Count from cBioPortal's `structuralVariantCount`. The field does not establish whether the count is of variants or samples. Optional. |
| `treatmentCount` | integer or null | Count from cBioPortal's `treatmentCount` in the publisher's units. The count is not converted to a number of patients or samples. Optional. |

### Reply_StudyImportTime

Native study import timestamp with unstated timezone; never an acquisition time. The parser additionally validates the calendar day, including leap years.

Type: string.

### Reply_StudyResourceCount

Counts and display metadata attached to one resource within a study.

| Field | Type | Meaning |
| --- | --- | --- |
| `cancerStudyIdentifier` | [Reply_StudyId](/reference/schemas/types/#reply_studyid) | Exact resource study scope. |
| `description` | string or null | Text explaining what the study resource contains. Optional. |
| `displayName` | string or null | Label used to display the resource in cBioPortal. Optional. |
| `openByDefault` | boolean | Whether cBioPortal opens this resource by default. |
| `patientCount` | integer or null | Number of patients counted within this resource alone. Optional. |
| `priority` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Source priority setting as text, with its original spelling. Optional. |
| `resourceId` | [Reply_StudyResourceId](#reply_studyresourceid) | cBioPortal identifier for the resource within the study. |
| `resourceType` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Category assigned to the resource by cBioPortal, independent of the units of its counts. Optional. |
| `sampleCount` | integer or null | Number of samples counted within this resource alone. Optional. |

### Reply_StudyResourceId

Exact cBioPortal resource identity scoped to one study.

Type: string.

</details>

## Next

[`biomcp get study`](/reference/commands/get-study/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
