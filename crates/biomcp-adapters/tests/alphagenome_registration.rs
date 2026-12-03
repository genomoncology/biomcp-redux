//! Feature alphagenome-registration: source admission retains required-key policy and terms.
use biomcp_adapters::{alphagenome::SPEC, registry};
use biomcp_fetch::{Credential, Fetch, FetchConfig, KeyPlace, KeyUse, SecretName};
use biomcp_test_support::wait::machine_wait;
use biomcp_types::{Reason, Source, Use};
#[test]
fn restricted_source_requires_its_own_key_before_any_provider_request()
-> Result<(), Box<dyn std::error::Error>> {
    let source = Source::AlphaGenome;
    let terms = registry::terms(source).ok_or("missing terms")?;
    assert_eq!(terms.usage, Use::Licensed);
    assert_eq!(terms.url, "https://alphagenome.google/terms");
    assert_eq!(SPEC.base, "https://gdmscience.googleapis.com");
    assert!(matches!(
        SPEC.key,
        KeyUse::Required(Credential {
            tier: biomcp_types::KeyTier::NoFallback,
            secret: SecretName::AlphaGenomeApiKey,
            place: KeyPlace::Header("x-goog-api-key")
        })
    ));
    assert!(registry::disabled(&["licensed".into()])?.contains(&source));
    let fetch = Fetch::open(FetchConfig {
        mode: biomcp_fetch::Mode::Offline,
        ..Default::default()
    })?;
    let request = biomcp_adapters::alphagenome::ScoreRequest::human_legacy(
        biodata::Build::GRCh38,
        "7".parse().unwrap(),
        140753336,
        "A",
        "T",
    )?;
    let leg = fetch.leg(
        &SPEC,
        fetch.deadline(machine_wait(std::time::Duration::from_secs(1))),
    );
    let result = biomcp_adapters::alphagenome::score(&leg, &request);
    assert!(
        matches!(result,Err(biomcp_fetch::RequestError::Source(error)) if error.reason == Reason::NoKey && error.source == source)
    );
    Ok(())
}
