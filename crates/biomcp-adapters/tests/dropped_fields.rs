//! Native fields that disappear across the public adapter boundary.
use biomcp_fetch::{Fetch, FetchConfig, KeyUse, Leg, Mode, RequestError, Secret, Secrets};
use serde_json::{Value, json};
use std::fmt::Debug;
use std::{collections::BTreeSet, fs, path::Path, time::Duration};

#[path = "dropped_fields/paths.rs"]
mod paths;

type Check<T = ()> = Result<T, Box<dyn std::error::Error>>;

fn check<T: Debug>(
    recording: &str,
    dropped: &str,
    project: impl Fn(&Leg<'_>) -> Result<T, RequestError>,
) -> Check {
    let path = Path::new(recording);
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/replies")
        .join(path);
    let mut record: Value = serde_json::from_slice(&fs::read(&file)?)?;
    let source_id = serde_json::from_value(record["source"].clone())?;
    let spec = biomcp_adapters::decl::decl(source_id).spec;
    let body = record
        .pointer("/exchanges/0/body/value")
        .filter(|body| body.is_object() || body.is_array())
        .ok_or("recorded JSON body missing")?
        .clone();
    let temp = tempfile::tempdir()?;
    let dir = temp.path().join("replay");
    let source = path
        .parent()
        .and_then(Path::file_name)
        .ok_or("source directory")?;
    fs::create_dir_all(dir.join(source))?;
    let output = dir
        .join(source)
        .join(path.file_name().ok_or("recording name")?);
    biomcp_test_support::recordings::cache_acquisition(&mut record, 42);
    let mut replay = |candidate: Value| -> Check<Result<String, RequestError>> {
        *record
            .pointer_mut("/exchanges/0/body/value")
            .ok_or("body missing")? = candidate;
        fs::write(&output, serde_json::to_vec(&record)?)?;
        let mut secrets = Secrets::default();
        if let KeyUse::Required(key) = spec.key {
            secrets.insert(key.secret, Secret::new("synthetic-replay-key"));
        }
        let fetch = Fetch::open(FetchConfig {
            mode: Mode::Replay { dir: dir.clone() },
            secrets,
            ..Default::default()
        })?;
        let leg = fetch.leg(spec, fetch.deadline(Duration::from_secs(30)));
        Ok(project(&leg).map(|mapped| format!("{mapped:?}")))
    };
    let baseline = replay(body.clone())??;
    let mut fields = BTreeSet::new();
    paths::paths(&body, &mut Vec::new(), &mut fields);
    let mut actual = BTreeSet::new();
    for field in fields {
        let mut candidate = body.clone();
        paths::remove(&mut candidate, &field);
        if replay(candidate)?.is_ok_and(|projection| projection == baseline) {
            actual.insert(paths::pointer(&field));
        }
    }
    let expected: BTreeSet<_> = dropped
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_owned)
        .collect();
    if actual != expected {
        return Err(format!(
            "{recording} dropped fields changed\n{}",
            actual
                .iter()
                .map(|path| format!("DROPPED {path}"))
                .collect::<Vec<_>>()
                .join("\n")
        )
        .into());
    }
    Ok(())
}

// Only the matching transport recording is available. Any change to the request
// identity or fixture makes the baseline fail before fields are compared.
macro_rules! source {
    ($name:ident, $recording:literal, |$leg:ident| $projection:expr) => {
        #[test]
        fn $name() -> Check {
            check(
                $recording,
                include_str!(concat!("dropped_fields/", stringify!($name), ".txt")),
                |$leg| $projection,
            )
        }
    };
}

use biomcp_adapters::{
    cpic, ctgov, faers, hotspots, hpa, hpo, interpro, litsense, maude, monarch, mutalyzer, nci,
    orcid, pubtator, string_db, variantvalidator,
};
use biomcp_types::{AdverseEventGet, PgxSearch, PhenotypeGet};

source!(
    ctgov,
    "trial/get/NCT04303780/ctgov/2a717e30f4d99aff554b4c5972dbcdfb329fc58a0b620d06354171fb2df9d49b.json",
    |leg| ctgov::detail::get(leg, "NCT04303780".parse().unwrap()).map(|(detail, _)| detail)
);

source!(
    nci,
    "nci/adapter-values/nci/0ff7f0680eaac3c3449fdeaf1991cb1d45fc79a573dd082b98072969924be141.json",
    |leg| nci::get(leg, "NCT05136196".parse().unwrap()).map(|(detail, _)| detail)
);

source!(
    faers,
    "adverse-event/faers-recorded-labels/faers/df82d5e9e15361c3af7d4441e80b1c12912d49210b1b005f8820c4d86b353d01.json",
    |leg| faers::detail::get(leg, &"27298481".parse().unwrap())
);

source!(
    maude,
    "adverse-event/adapter-values/maude/maude/e319837454cf0af469c2eb3fb559e4e98e60ed6a9b2b5736910294030d025ade.json",
    |leg| {
        let query: AdverseEventGet =
            serde_json::from_value(json!({"id":"160","source":"maude"})).unwrap();
        maude::get(leg, &query)
    }
);

source!(
    cpic,
    "pgx/cpic-synthetic/cpic/d7403c58b0fd0c234f20935355e02fb360d607c0d0c8faa4544938d4127948de.json",
    |leg| {
        let query: PgxSearch =
            serde_json::from_value(json!({"gene":"DPYD","source":"cpic"})).unwrap();
        cpic::search(leg, &query)
    }
);

source!(
    hotspots,
    "variant/hotspots-caid/hotspots/ce16a52f7273398e212b7a2936a6632ef8fd69f2a4c5e4dc750bf38ffdbe4fe8.json",
    |leg| hotspots::gene(leg, &"BRAF".parse().unwrap())
);

source!(
    hpa,
    "gene/expression/hpa/e4e87df6f04fe798b33820464253401a35ceefcc7d40cdd966adfc68d5bf56b6.json",
    |leg| hpa::expression(leg, &"ENSG00000066405".parse().unwrap())
);

source!(
    hpo,
    "phenotype/synthetic/hpo/8895429e687848cdf57d513727003f947582e6e5ba7ad8dadf24b69f664e9531.json",
    |leg| {
        let query: PhenotypeGet =
            serde_json::from_value(json!({"id":"HP:0000001","source":"hpo"})).unwrap();
        hpo::get(leg, &query)
    }
);

source!(
    interpro,
    "protein/examples/interpro/af1cf634fa4548e459a8749e851eb0b636824e9713f2decc18b7be13b1e7fdca.json",
    |leg| interpro::page(leg, &"P00533".parse().unwrap(), None, 25)
);

source!(
    litsense,
    "article/litsense/full-window/litsense/68325abd2abb819a17a7f02bdc94cdce1a705f282b312a9712c7e997337d91dd.json",
    |leg| litsense::search(leg, "xqzvw zzyzxq kinase")
);

source!(
    monarch,
    "phenotype/synthetic/monarch/1bc8f8a666921496086ca6e3f19a78d701c1e0a24d56427d37c3e749b25b87fd.json",
    |leg| {
        let query: PhenotypeGet =
            serde_json::from_value(json!({"id":"HP:0000001","source":"monarch"})).unwrap();
        monarch::phenotype::get(leg, &query)
    }
);

source!(
    mutalyzer,
    "variant/adapter-values/mutalyzer/mutalyzer/0777682dc5ded283b48176a5fd5b6edd316b9f68879a26a39deb55ed93d1087e.json",
    |leg| mutalyzer::normalize(leg, "NM_004333.4:c.1799T>A")
);

source!(
    variantvalidator,
    "variant/normalization/variantvalidator/variantvalidator/3e97ce615c9ffbb3ccf4a32f45c50ec61c3275b128f6199d0c94ac14dfb20c61.json",
    |leg| variantvalidator::normalize(leg, "NM_004333.4:c.1799T>A", biodata::Build::GRCh38)
);

source!(
    orcid,
    "orcid/visibility/orcid/2b31473964f95f3eb40644f2f369b986916425802f8b7040537a48fd09b69485.json",
    |leg| orcid::works(leg, &"0000-0000-0000-0925".parse().unwrap())
);

source!(
    pubtator,
    "article/annotations/synthetic-key-domains/pubtator/9b8cd1569f8a677a1806757a5adeebcb55406cd068cc6cb901e8e0ff8b4f2720.json",
    |leg| pubtator::annotations(leg, &["33123537".parse().unwrap()])
);

source!(
    string_db,
    "protein/string-interactions/string-db/2b6093537f10ad8055f6fa9a67cb15f543e5ac75a4244acad118f5794097b667.json",
    |leg| string_db::partners(leg, &"Q14191".parse().unwrap())
);
