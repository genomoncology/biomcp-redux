---
title: biomcp get
description: "The BioMCP 1.0.0 command biomcp get: Retrieve one entity and its
  source sections."
goal: Look up the arguments, sections and examples of biomcp get.
reader: A BioMCP user or agent checking one command
sidebar:
  label: get
kind: reference
verified: 2026-12-03
---

`biomcp get` is a command of BioMCP 1.0.0, the command-line tool and MCP server that reads biomedical data sources. It retrieve one [entity](/concepts/progressive-disclosure/) and its source sections. This page lists its examples and reply.

The program's help describes it:

> Retrieve one entity and its source sections.

## Usage

```text
biomcp get
```

## Examples

The program's help gives this example.

```sh
biomcp get biomarker C96022
```

## Reply

The reply is one JSON object. Its schema is one of [`biomcp.adverse-event-devices/5`](/reference/schemas/biomcp-adverse-event-devices-5/), [`biomcp.adverse-event-drugs/5`](/reference/schemas/biomcp-adverse-event-drugs-5/), [`biomcp.adverse-event-faers-card/6`](/reference/schemas/biomcp-adverse-event-faers-card-6/), [`biomcp.adverse-event-identifiers/5`](/reference/schemas/biomcp-adverse-event-identifiers-5/), [`biomcp.adverse-event-maude-card/5`](/reference/schemas/biomcp-adverse-event-maude-card-5/), [`biomcp.adverse-event-narrative/5`](/reference/schemas/biomcp-adverse-event-narrative-5/), [`biomcp.adverse-event-reactions/7`](/reference/schemas/biomcp-adverse-event-reactions-7/), [`biomcp.article-cards/10`](/reference/schemas/biomcp-article-cards-10/), [`biomcp.author-card/7`](/reference/schemas/biomcp-author-card-7/), [`biomcp.biomarker-result/5`](/reference/schemas/biomcp-biomarker-result-5/), [`biomcp.cell-line-card/9`](/reference/schemas/biomcp-cell-line-card-9/), [`biomcp.cell-line-chembl/8`](/reference/schemas/biomcp-cell-line-chembl-8/), [`biomcp.cell-line-identity/7`](/reference/schemas/biomcp-cell-line-identity-7/), [`biomcp.cell-line-names/6`](/reference/schemas/biomcp-cell-line-names-6/), [`biomcp.cell-line-variants/8`](/reference/schemas/biomcp-cell-line-variants-8/), [`biomcp.cell-line-xrefs/7`](/reference/schemas/biomcp-cell-line-xrefs-7/), [`biomcp.diagnostic-card/5`](/reference/schemas/biomcp-diagnostic-card-5/), [`biomcp.diagnostic-conditions/7`](/reference/schemas/biomcp-diagnostic-conditions-7/), [`biomcp.diagnostic-genes/7`](/reference/schemas/biomcp-diagnostic-genes-7/), [`biomcp.diagnostic-methods/5`](/reference/schemas/biomcp-diagnostic-methods-5/), [`biomcp.diagnostic-regulatory/4`](/reference/schemas/biomcp-diagnostic-regulatory-4/), [`biomcp.diagnostic-summary/2`](/reference/schemas/biomcp-diagnostic-summary-2/), [`biomcp.diagnostic-supplements/4`](/reference/schemas/biomcp-diagnostic-supplements-4/), [`biomcp.disease-card/7`](/reference/schemas/biomcp-disease-card-7/), [`biomcp.disease-genes/10`](/reference/schemas/biomcp-disease-genes-10/), [`biomcp.disease-hierarchy/6`](/reference/schemas/biomcp-disease-hierarchy-6/), [`biomcp.disease-hpo-page/1`](/reference/schemas/biomcp-disease-hpo-page-1/), [`biomcp.disease-incidence/8`](/reference/schemas/biomcp-disease-incidence-8/), [`biomcp.disease-page/6`](/reference/schemas/biomcp-disease-page-6/), [`biomcp.disease-phenotypes/10`](/reference/schemas/biomcp-disease-phenotypes-10/), [`biomcp.disease-prevalence/2`](/reference/schemas/biomcp-disease-prevalence-2/), [`biomcp.disease-sites/7`](/reference/schemas/biomcp-disease-sites-7/), [`biomcp.disease-survival/8`](/reference/schemas/biomcp-disease-survival-8/), [`biomcp.disease-synonyms/6`](/reference/schemas/biomcp-disease-synonyms-6/), [`biomcp.disease-validity/1`](/reference/schemas/biomcp-disease-validity-1/), [`biomcp.disease-xrefs/6`](/reference/schemas/biomcp-disease-xrefs-6/), [`biomcp.drug-approvals/9`](/reference/schemas/biomcp-drug-approvals-9/), [`biomcp.drug-card/7`](/reference/schemas/biomcp-drug-card-7/), [`biomcp.drug-civic/12`](/reference/schemas/biomcp-drug-civic-12/), [`biomcp.drug-essential-medicines/1`](/reference/schemas/biomcp-drug-essential-medicines-1/), [`biomcp.drug-indications/10`](/reference/schemas/biomcp-drug-indications-10/), [`biomcp.drug-interactions/9`](/reference/schemas/biomcp-drug-interactions-9/), [`biomcp.drug-label-history/1`](/reference/schemas/biomcp-drug-label-history-1/), [`biomcp.drug-label/8`](/reference/schemas/biomcp-drug-label-8/), [`biomcp.drug-markets/2`](/reference/schemas/biomcp-drug-markets-2/), [`biomcp.drug-recall-card/4`](/reference/schemas/biomcp-drug-recall-card-4/), [`biomcp.drug-regulatory/8`](/reference/schemas/biomcp-drug-regulatory-8/), [`biomcp.drug-safety-communication/1`](/reference/schemas/biomcp-drug-safety-communication-1/), [`biomcp.drug-sections/3`](/reference/schemas/biomcp-drug-sections-3/), [`biomcp.drug-targets/9`](/reference/schemas/biomcp-drug-targets-9/), [`biomcp.drug-who-card/4`](/reference/schemas/biomcp-drug-who-card-4/), [`biomcp.drug-xrefs/6`](/reference/schemas/biomcp-drug-xrefs-6/), [`biomcp.gene-cards/14`](/reference/schemas/biomcp-gene-cards-14/), [`biomcp.gwas-ancestries/6`](/reference/schemas/biomcp-gwas-ancestries-6/), [`biomcp.gwas-association/7`](/reference/schemas/biomcp-gwas-association-7/), [`biomcp.gwas-loci/5`](/reference/schemas/biomcp-gwas-loci-5/), [`biomcp.gwas-page/9`](/reference/schemas/biomcp-gwas-page-9/), [`biomcp.gwas-study/7`](/reference/schemas/biomcp-gwas-study-7/), [`biomcp.nci-trial-cards/9`](/reference/schemas/biomcp-nci-trial-cards-9/), [`biomcp.pathway-card/11`](/reference/schemas/biomcp-pathway-card-11/), [`biomcp.pgx-annotation/6`](/reference/schemas/biomcp-pgx-annotation-6/), [`biomcp.pgx-annotations/6`](/reference/schemas/biomcp-pgx-annotations-6/), [`biomcp.pgx-card/5`](/reference/schemas/biomcp-pgx-card-5/), [`biomcp.pgx-diplotype/5`](/reference/schemas/biomcp-pgx-diplotype-5/), [`biomcp.pgx-guidelines/5`](/reference/schemas/biomcp-pgx-guidelines-5/), [`biomcp.pgx-recommendations/6`](/reference/schemas/biomcp-pgx-recommendations-6/), [`biomcp.phenotype-ancestors/2`](/reference/schemas/biomcp-phenotype-ancestors-2/), [`biomcp.phenotype-card/6`](/reference/schemas/biomcp-phenotype-card-6/), [`biomcp.phenotype-diseases/8`](/reference/schemas/biomcp-phenotype-diseases-8/), [`biomcp.phenotype-genes/8`](/reference/schemas/biomcp-phenotype-genes-8/), [`biomcp.phenotype-hierarchy/6`](/reference/schemas/biomcp-phenotype-hierarchy-6/), [`biomcp.phenotype-synonyms/5`](/reference/schemas/biomcp-phenotype-synonyms-5/), [`biomcp.phenotype-xrefs/5`](/reference/schemas/biomcp-phenotype-xrefs-5/), [`biomcp.protein-card/13`](/reference/schemas/biomcp-protein-card-13/), [`biomcp.protein-function/5`](/reference/schemas/biomcp-protein-function-5/), [`biomcp.study-card/8`](/reference/schemas/biomcp-study-card-8/), [`biomcp.study-copy-number/1`](/reference/schemas/biomcp-study-copy-number-1/), [`biomcp.study-files/4`](/reference/schemas/biomcp-study-files-4/), [`biomcp.study-mutations/2`](/reference/schemas/biomcp-study-mutations-2/), [`biomcp.study-profiles/5`](/reference/schemas/biomcp-study-profiles-5/), [`biomcp.study-sample-lists/5`](/reference/schemas/biomcp-study-sample-lists-5/), [`biomcp.study-samples/2`](/reference/schemas/biomcp-study-samples-2/), [`biomcp.study-structural-variants/1`](/reference/schemas/biomcp-study-structural-variants-1/), [`biomcp.trial-cards/11`](/reference/schemas/biomcp-trial-cards-11/), [`biomcp.variant-card/16`](/reference/schemas/biomcp-variant-card-16/), whose page lists its fields.

## Next

The [commands index](/reference/commands/) lists every command.
