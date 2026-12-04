//! Checked source replies mapped into shared human gene values.
#![cfg_attr(
    not(feature = "fetch"),
    expect(
        dead_code,
        unused_imports,
        reason = "Without fetch only the source conversions build; the adapters' other helpers stay unused."
    )
)]
#[macro_use]
mod feature;

/// Public conversions from saved source replies to BioData records.
mod convert;
pub use convert::ConvertError;
pub mod article_rights;
mod mapped;
mod native_positions;
pub use native_positions::NativePositions;
pub mod pubmed;
mod raw;
pub use mapped::{Mapped, Refusal};
/// ClinicalTrials.gov native search.
pub mod ctgov;
/// FAERS publisher declaration.
pub mod faers;
pub mod jats;
/// MAUDE publisher declaration.
pub mod maude;
pub mod mydisease;
mod native_text;
#[cfg(test)]
mod native_text_tests;
/// Explicit keyed NCI native trials.
pub mod nci;
pub mod ols;
mod openfda;
pub mod orphadata;
pub mod registry;
mod source_date;
mod source_text;
mod text_parts;
mod xml_element;

#[cfg(feature = "fetch")]
/// Restricted AlphaGenome prediction service.
pub mod alphagenome;
#[cfg(feature = "fetch")]
mod bundle_mapping;
#[cfg(feature = "fetch")]
pub mod civic;
#[cfg(feature = "fetch")]
pub mod clingen;
#[cfg(feature = "fetch")]
pub mod complex_portal;
#[cfg(feature = "fetch")]
mod curation;
#[cfg(feature = "fetch")]
pub mod gnomad;
#[cfg(feature = "fetch")]
pub mod hgnc;
#[cfg(feature = "fetch")]
/// Direct HPO publisher policy.
pub mod hpo;
#[cfg(feature = "fetch")]
pub mod interpro;
#[cfg(feature = "fetch")]
pub mod mygene;
#[cfg(feature = "fetch")]
/// Keyed OncoKB gene annotations.
pub mod oncokb;
#[cfg(feature = "fetch")]
mod quota_policy;
#[cfg(feature = "fetch")]
pub mod quotas;
#[cfg(feature = "fetch")]
pub mod reactome;
#[cfg(feature = "fetch")]
mod strict_input;
#[cfg(feature = "fetch")]
pub mod string_db;
#[cfg(feature = "fetch")]
pub mod uniprot;
#[cfg(feature = "fetch")]
pub mod wikipathways;
#[cfg(feature = "fetch")]
pub use curation::{CurationLookup, CurationMatches};
#[cfg(feature = "fetch")]
pub mod allele_registry;
#[cfg(feature = "fetch")]
mod assertion;
#[cfg(feature = "fetch")]
/// Explicit cohort sample observations.
pub mod cbioportal;
#[cfg(feature = "fetch")]
pub mod chembl;
#[cfg(feature = "fetch")]
pub mod clinvar;
#[cfg(feature = "fetch")]
pub mod dailymed;
#[cfg(feature = "fetch")]
pub mod ddinter;
#[cfg(feature = "fetch")]
/// Disease publisher policy and pre-request component admission.
pub mod disease_sources;
#[cfg(feature = "fetch")]
/// Drug publisher declarations and independently labeled aggregator fields.
pub mod drug_sources;
#[cfg(feature = "fetch")]
pub mod drugsfda;
#[cfg(feature = "fetch")]
/// EMA medicines bundle, fetched on first read and refreshed by explicit synchronization.
pub mod ema;
#[cfg(feature = "fetch")]
pub mod erepo;
#[cfg(feature = "fetch")]
pub mod europepmc;
#[cfg(feature = "fetch")]
pub mod gencc;
#[cfg(feature = "fetch")]
pub mod guidance;
#[cfg(feature = "fetch")]
/// GWAS Catalog v2 exact rsID associations.
pub mod gwas;
#[cfg(feature = "fetch")]
pub mod hotspots;
#[cfg(feature = "fetch")]
pub mod hpa;
#[cfg(feature = "fetch")]
pub mod icite;
#[cfg(feature = "fetch")]
/// Authenticated checks of the registered source credentials.
pub mod key_check;
#[cfg(feature = "fetch")]
/// Sentence resemblance in native provider order.
pub mod litsense;
#[cfg(feature = "fetch")]
/// Exact variant publication lookup.
pub mod litvar;
#[cfg(feature = "fetch")]
pub mod monarch;
#[cfg(feature = "fetch")]
pub mod mutalyzer;
#[cfg(feature = "fetch")]
/// MyChem literal native candidate and document identity adapter.
pub mod mychem;
#[cfg(feature = "fetch")]
pub mod myvariant;
#[cfg(feature = "fetch")]
/// NIH RePORTER research project grants.
pub mod nih_reporter;
#[cfg(feature = "fetch")]
pub mod openfda_label;
#[cfg(feature = "fetch")]
pub mod opentargets;
#[cfg(feature = "fetch")]
/// Exact public ORCID person and whole works records.
pub mod orcid;
#[cfg(feature = "fetch")]
/// Semantic Scholar graph metadata under one shared optional-key quota.
pub mod pdf;
#[cfg(feature = "fetch")]
pub mod pmc_oa;
#[cfg(feature = "fetch")]
pub mod pubtator;
#[cfg(feature = "fetch")]
mod received;
#[cfg(feature = "fetch")]
pub mod seer;
#[cfg(feature = "fetch")]
pub mod semantic_scholar;
#[cfg(feature = "fetch")]
pub mod sheet;
#[cfg(feature = "fetch")]
pub mod variantvalidator;
#[cfg(feature = "fetch")]
pub use received::received_date;
#[cfg(feature = "fetch")]
/// Adverse event publisher declarations and component admission.
pub mod adverse_event_sources;
#[cfg(feature = "fetch")]
/// Literal Cellosaurus discovery and exact cell identity.
pub mod cellosaurus;
#[cfg(feature = "fetch")]
/// ClinPGx publisher policy.
pub mod clinpgx;
#[cfg(feature = "fetch")]
/// CPIC publisher policy.
pub mod cpic;
#[cfg(feature = "fetch")]
/// Exact native FDA clearance retrieval.
pub mod fda_510k;
#[cfg(feature = "fetch")]
/// FDA companion table publisher policy.
pub mod fda_cdx;
#[cfg(feature = "fetch")]
/// Native medical device recall records and exact enforcement classification.
pub mod fda_device_recall;
#[cfg(feature = "fetch")]
/// Native FDA drug enforcement records.
pub mod fda_drug_recall;
#[cfg(feature = "fetch")]
/// FDA Drug Safety Communications from FDA's index and pages.
pub mod fda_dsc;
#[cfg(feature = "fetch")]
mod fda_html;
#[cfg(feature = "fetch")]
/// openFDA PMA publisher policy.
pub mod fda_pma;
#[cfg(feature = "fetch")]
pub mod fda_signals;
#[cfg(feature = "fetch")]
pub mod fda_withdrawals;
#[cfg(feature = "fetch")]
/// Diagnostic publisher declarations; command dispatch is not yet implemented.
pub mod gtr;
#[cfg(feature = "fetch")]
mod native_window;
#[cfg(feature = "fetch")]
#[cfg(test)]
mod native_window_tests;
#[cfg(feature = "fetch")]
mod openfda_key;
#[cfg(feature = "fetch")]
/// Shared pharmacogenomics publisher policy.
pub mod pgx_sources;
#[cfg(feature = "fetch")]
/// Dated local FDA Purple Book snapshot.
pub mod purple_book;
#[cfg(feature = "fetch")]
/// Explicit CDC WONDER vaccine report summaries.
pub mod vaers;
#[cfg(feature = "fetch")]
/// WHO Model List of Essential Medicines listings from the WHO eEML.
pub mod who_eml;
#[cfg(feature = "fetch")]
/// WHO export publisher policy.
pub mod who_ivd;
#[cfg(feature = "fetch")]
/// WHO finished pharmaceutical product prequalification.
pub mod who_pq;
#[cfg(feature = "fetch")]
pub use native_window::{NativeWindow, native_page_short};
#[cfg(feature = "fetch")]
mod graphql;
#[cfg(feature = "fetch")]
pub use openfda::NamePageError;
#[cfg(feature = "fetch")]
/// Adapter-owned source and bundle declarations.
pub mod decl;
#[cfg(feature = "fetch")]
mod device_search;
