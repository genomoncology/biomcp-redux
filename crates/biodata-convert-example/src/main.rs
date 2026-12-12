//! Turn one saved source reply into its BioData record and print it as JSON.
//!
//! Usage: `biodata-convert-example SOURCE FILE [TERMS | REQUEST]`, where SOURCE is one of `cbioportal`,
//! `cellosaurus`, `chembl`, `ctgov`, `ctgov-results`, `nci`, `nci-organizations`, `nci-biomarkers`,
//! `faers`, `hpa`, `maude`, `mydisease`, `nih-reporter`, `ols`, `orphadata`, `pubmed`, `reactome`,
//! `seer`, `string-db`, `gtr`, `fda-pma`, `fda-510k`, `fda-device-recall`, `fda-cdx`,
//! `pubmed-indexing`, `icite`, `litsense`, `litvar`, `pmc-oa-figures`, `pmc-oa-supplements`,
//! `pubtator`, `semantic-scholar-pdf`, `semantic-scholar-tldr`, `gwas`, `gnomad`, `vaers`, `civic`,
//! `oncokb`, `hotspots`, `myvariant-cosmic`, `myvariant-transcripts`, `clinvar`, `erepo`,
//! `gnomad-constraint`, `clingen-validity`, `clingen-dosage`, `gencc`, `oncokb-gene`,
//! `civic-gene`, `hgnc-withdrawn`, `hpo`, `monarch` or `wikipathways`, and FILE holds the
//! source's reply body (for `gtr`, the decompressed test-version report; for `pmc-oa-*`, the
//! article's JATS XML; for the ClinGen, GenCC and HGNC sources, the whole downloaded file; for
//! `wikipathways`, one of its two JSON catalogs). For `monarch`, TERMS names the HP terms the
//! similarity search asked about, comma-separated and in the request's order.
//!
//! SOURCE may also be `alphagenome`, whose reply decodes only against its request: FILE holds the
//! gRPC response body and the third argument names the file holding the request BioMCP sent.
use biomcp_adapters::{
    ConvertError, cbioportal, cellosaurus, chembl, civic, clingen, clinvar, ctgov, erepo, faers,
    fda_510k, fda_cdx, fda_device_recall, fda_pma, gencc, gnomad, gtr, gwas, hgnc, hotspots, hpa,
    hpo, icite, litsense, litvar, maude, monarch, mydisease, myvariant, nci, nih_reporter, ols,
    oncokb, orphadata, pmc_oa, pubmed, pubtator, reactome, seer, semantic_scholar, string_db,
    vaers, wikipathways,
};
use std::io::Write as _;
use std::process::ExitCode;

fn json<T: serde::Serialize>(value: Result<T, ConvertError>) -> Result<serde_json::Value, String> {
    serde_json::to_value(value.map_err(|error| error.to_string())?).map_err(|e| e.to_string())
}

/// Gene-section sources: each record beside the gene identity its source files it under.
fn gene_section(source: &str, reply: &[u8]) -> Option<Result<serde_json::Value, String>> {
    Some(match source {
        "gnomad-constraint" => json(gnomad::to_constraint(reply)),
        "clingen-validity" => json(clingen::to_validity(reply)),
        "clingen-dosage" => json(clingen::to_dosage(reply)),
        "gencc" => json(gencc::to_submissions(reply)),
        "oncokb-gene" => json(oncokb::to_gene(reply)),
        "civic-gene" => json(civic::to_gene(reply)),
        "hgnc-withdrawn" => json(hgnc::to_withdrawn(reply)),
        _ => return None,
    })
}

/// Read a reply against the comma-separated terms its request named, in the request's order.
fn with_terms<T: std::str::FromStr, R: serde::Serialize>(
    terms: Option<&str>,
    reply: &[u8],
    convert: fn(&[T], &[u8]) -> Result<R, ConvertError>,
) -> Result<serde_json::Value, String> {
    let terms = terms
        .ok_or("this source needs the request's terms")?
        .split(',')
        .map(|term| term.parse().map_err(|_| format!("not a term: {term}")))
        .collect::<Result<Vec<T>, String>>()?;
    json(convert(&terms, reply))
}

/// Phenotype and pathway sources; Monarch's similarity search reads its rows against the terms
/// the request named.
fn phenotype(
    source: &str,
    reply: &[u8],
    terms: Option<&str>,
) -> Option<Result<serde_json::Value, String>> {
    Some(match source {
        "hpo" => json(hpo::to_term(reply)),
        "wikipathways" => json(wikipathways::to_pathways(reply)),
        "monarch" => with_terms(terms, reply, monarch::to_phenotype_matches),
        _ => return None,
    })
}

/// AlphaGenome's scoring reply, read against the saved request the third argument names.
fn alphagenome(reply: &[u8], request: Option<&str>) -> Result<serde_json::Value, String> {
    let path = request.ok_or("this source needs the file holding the request")?;
    let request = std::fs::read(path).map_err(|error| format!("{path}: {error}"))?;
    json(biomcp_adapters::alphagenome::to_values(&request, reply))
}

fn convert(source: &str, reply: &[u8], terms: Option<&str>) -> Result<serde_json::Value, String> {
    if let Some(record) = gene_section(source, reply).or_else(|| phenotype(source, reply, terms)) {
        return record;
    }
    match source {
        "cbioportal" => json(cbioportal::to_mutations(reply)),
        "cellosaurus" => json(cellosaurus::to_release(reply)),
        "chembl" => json(chembl::to_cells(reply)),
        "ctgov" => json(ctgov::to_trial(reply)),
        "ctgov-results" => json(ctgov::to_trial_results(reply)),
        "nci" => json(nci::to_trial(reply)),
        "nci-organizations" => json(nci::to_organizations(reply)),
        "nci-biomarkers" => json(nci::to_biomarkers(reply)),
        "faers" => json(faers::to_report(reply)),
        "hpa" => json(hpa::to_expression(reply)),
        "maude" => json(maude::to_reports(reply)),
        "mydisease" => json(mydisease::to_disease(reply)),
        "nih-reporter" => json(nih_reporter::to_grants(reply)),
        "ols" => json(ols::to_disease(reply)),
        "orphadata" => json(orphadata::to_diseases(reply)),
        "pubmed" => json(pubmed::to_articles(reply)),
        "reactome" => json(reactome::to_pathways(reply)),
        "seer" => json(seer::to_sites(reply)),
        "string-db" => json(string_db::to_interactions(reply)),
        "gtr" => json(gtr::to_test_versions(reply)),
        "fda-pma" => json(fda_pma::to_submissions(reply)),
        "fda-510k" => json(fda_510k::to_clearances(reply)),
        "fda-device-recall" => json(fda_device_recall::to_recalls(reply)),
        "fda-cdx" => json(fda_cdx::to_relations(reply)),
        "pubmed-indexing" => json(pubmed::to_indexing(reply)),
        "icite" => json(icite::to_citation_counts(reply)),
        "litsense" => json(litsense::to_sentences(reply)),
        "litvar" => json(litvar::to_candidates(reply)),
        "pmc-oa-figures" => json(pmc_oa::to_figure_captions(reply)),
        "pmc-oa-supplements" => json(pmc_oa::to_supplement_files(reply)),
        "pubtator" => json(pubtator::to_annotations(reply)),
        "semantic-scholar-pdf" => json(semantic_scholar::to_pdf_link(reply)),
        "semantic-scholar-tldr" => json(semantic_scholar::to_tldr(reply)),
        "gwas" => json(gwas::to_association(reply)),
        "gnomad" => json(gnomad::variant::to_population(reply)),
        "vaers" => json(vaers::to_table(reply)),
        "civic" => json(civic::to_profiles(reply)),
        "oncokb" => json(oncokb::to_variant(reply)),
        "hotspots" => json(hotspots::to_hotspots(reply)),
        "myvariant-cosmic" => json(myvariant::to_cosmic(reply)),
        "myvariant-transcripts" => json(myvariant::to_transcripts(reply)),
        "clinvar" => json(clinvar::to_assertions(reply)),
        "erepo" => json(erepo::to_assertions(reply)),
        "alphagenome" => alphagenome(reply, terms),
        other => Err(format!("unknown source {other}")),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (source, path, terms) = match args.as_slice() {
        [source, path] => (source, path, None),
        [source, path, terms] => (source, path, Some(terms.as_str())),
        _ => {
            let _ = writeln!(
                std::io::stderr(),
                "usage: biodata-convert-example SOURCE FILE [TERMS | REQUEST]"
            );
            return ExitCode::FAILURE;
        }
    };
    let result = std::fs::read(path)
        .map_err(|error| format!("{path}: {error}"))
        .and_then(|reply| convert(source, &reply, terms));
    match result {
        Ok(record) => {
            let _ = writeln!(std::io::stdout(), "{record:#}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            let _ = writeln!(std::io::stderr(), "{source}: {error}");
            ExitCode::FAILURE
        }
    }
}
