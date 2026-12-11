//! Turn one saved source reply into its BioData record and print it as JSON.
//!
//! Usage: `biodata-convert-example SOURCE FILE`, where SOURCE is one of `cbioportal`,
//! `cellosaurus`, `chembl`, `ctgov`, `ctgov-results`, `nci`, `nci-organizations`, `nci-biomarkers`,
//! `faers`, `hpa`, `maude`, `mydisease`, `nih-reporter`, `ols`, `orphadata`, `pubmed`, `reactome`,
//! `seer`, `string-db`, `gtr`, `fda-pma`, `fda-510k`, `fda-device-recall`, `fda-cdx`,
//! `pubmed-indexing`, `icite`, `litsense`, `litvar`, `pmc-oa-figures`, `pmc-oa-supplements`,
//! `pubtator`, `semantic-scholar-pdf`, `semantic-scholar-tldr`, `gwas`, `gnomad`, `vaers`, `civic`,
//! `oncokb`, `hotspots`, `myvariant-cosmic`, `myvariant-transcripts`, `clinvar` or `erepo`, and
//! FILE holds the source's reply body (for `gtr`, the decompressed test-version report; for
//! `pmc-oa-*`, the article's JATS XML).
use biomcp_adapters::{
    ConvertError, cbioportal, cellosaurus, chembl, civic, clinvar, ctgov, erepo, faers, fda_510k,
    fda_cdx, fda_device_recall, fda_pma, gnomad, gtr, gwas, hotspots, hpa, icite, litsense, litvar,
    maude, mydisease, myvariant, nci, nih_reporter, ols, oncokb, orphadata, pmc_oa, pubmed,
    pubtator, reactome, seer, semantic_scholar, string_db, vaers,
};
use std::io::Write as _;
use std::process::ExitCode;

fn convert(source: &str, reply: &[u8]) -> Result<serde_json::Value, String> {
    fn json<T: serde::Serialize>(
        value: Result<T, ConvertError>,
    ) -> Result<serde_json::Value, String> {
        serde_json::to_value(value.map_err(|error| error.to_string())?).map_err(|e| e.to_string())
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
        other => Err(format!("unknown source {other}")),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [source, path] = args.as_slice() else {
        let _ = writeln!(
            std::io::stderr(),
            "usage: biodata-convert-example SOURCE FILE"
        );
        return ExitCode::FAILURE;
    };
    let result = std::fs::read(path)
        .map_err(|error| format!("{path}: {error}"))
        .and_then(|reply| convert(source, &reply));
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
