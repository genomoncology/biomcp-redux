---
title: biomcp search
description: "The BioMCP 1.0.0 command biomcp search: Search source records by
  entity and checked filters."
goal: Look up the arguments, sections and examples of biomcp search.
reader: A BioMCP user or agent checking one command
sidebar:
  label: search
kind: reference
verified: 2026-12-03
---

`biomcp search` is a command of BioMCP 1.0.0, the command-line tool and MCP server that reads biomedical data sources. It search source records by [entity](/concepts/progressive-disclosure/) and checked filters. This page lists its examples and reply.

The program's help describes it:

> Search source records by entity and checked filters.

## Usage

```text
biomcp search
```

## Examples

The program's help gives this example.

```sh
biomcp search biomarker --source nci --name PD-L1
```

## Reply

The reply is one JSON object. Its schema is one of [`biomcp.adverse-event-page/7`](/reference/schemas/biomcp-adverse-event-page-7/), [`biomcp.article-page/11`](/reference/schemas/biomcp-article-page-11/), [`biomcp.author-page/6`](/reference/schemas/biomcp-author-page-6/), [`biomcp.biomarker-page/5`](/reference/schemas/biomcp-biomarker-page-5/), [`biomcp.cell-line-filtered-page/2`](/reference/schemas/biomcp-cell-line-filtered-page-2/), [`biomcp.cell-line-page/8`](/reference/schemas/biomcp-cell-line-page-8/), [`biomcp.diagnostic-companion/6`](/reference/schemas/biomcp-diagnostic-companion-6/), [`biomcp.diagnostic-page/7`](/reference/schemas/biomcp-diagnostic-page-7/), [`biomcp.disease-hpo-page/1`](/reference/schemas/biomcp-disease-hpo-page-1/), [`biomcp.disease-page/6`](/reference/schemas/biomcp-disease-page-6/), [`biomcp.disease-sites/7`](/reference/schemas/biomcp-disease-sites-7/), [`biomcp.drug-fda-page/8`](/reference/schemas/biomcp-drug-fda-page-8/), [`biomcp.drug-page/8`](/reference/schemas/biomcp-drug-page-8/), [`biomcp.drug-purple-book-page/1`](/reference/schemas/biomcp-drug-purple-book-page-1/), [`biomcp.drug-purple-book-products/1`](/reference/schemas/biomcp-drug-purple-book-products-1/), [`biomcp.drug-recall-page/5`](/reference/schemas/biomcp-drug-recall-page-5/), [`biomcp.drug-safety-communications/1`](/reference/schemas/biomcp-drug-safety-communications-1/), [`biomcp.drug-safety-signal-page/1`](/reference/schemas/biomcp-drug-safety-signal-page-1/), [`biomcp.drug-who-page/6`](/reference/schemas/biomcp-drug-who-page-6/), [`biomcp.drug-withdrawal-page/1`](/reference/schemas/biomcp-drug-withdrawal-page-1/), [`biomcp.gene-page/9`](/reference/schemas/biomcp-gene-page-9/), [`biomcp.grant-page/1`](/reference/schemas/biomcp-grant-page-1/), [`biomcp.gwas-page/9`](/reference/schemas/biomcp-gwas-page-9/), [`biomcp.gwas-study-page/2`](/reference/schemas/biomcp-gwas-study-page-2/), [`biomcp.nci-trial-page/11`](/reference/schemas/biomcp-nci-trial-page-11/), [`biomcp.organization-page/5`](/reference/schemas/biomcp-organization-page-5/), [`biomcp.pathway-page/9`](/reference/schemas/biomcp-pathway-page-9/), [`biomcp.pgx-discovery/1`](/reference/schemas/biomcp-pgx-discovery-1/), [`biomcp.pgx-page/7`](/reference/schemas/biomcp-pgx-page-7/), [`biomcp.phenotype-matches/2`](/reference/schemas/biomcp-phenotype-matches-2/), [`biomcp.phenotype-search/6`](/reference/schemas/biomcp-phenotype-search-6/), [`biomcp.protein-page/6`](/reference/schemas/biomcp-protein-page-6/), [`biomcp.study-page/6`](/reference/schemas/biomcp-study-page-6/), [`biomcp.trial-page/18`](/reference/schemas/biomcp-trial-page-18/), [`biomcp.vaers-summary/6`](/reference/schemas/biomcp-vaers-summary-6/), [`biomcp.variant-page/17`](/reference/schemas/biomcp-variant-page-17/), whose page lists its fields.

## Next

The [commands index](/reference/commands/) lists every command.
