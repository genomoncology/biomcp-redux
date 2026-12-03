//! Reuse the recorded NCI trial to check its shared trial identity.
use biomcp_adapters::nci::Trial;
use serde_json::Value;

#[test]
fn nci_maps_a_recorded_trial_to_the_shared_card() -> Result<(), Box<dyn std::error::Error>> {
    let recording: Value = serde_json::from_str(include_str!(
        "../../../tests/replies/nci/adapter-values/nci/0ff7f0680eaac3c3449fdeaf1991cb1d45fc79a573dd082b98072969924be141.json"
    ))?;
    let body = recording
        .pointer("/exchanges/0/body/value")
        .ok_or("recorded body missing")?;
    let trial: Trial = serde_json::from_value(body.clone())?;
    let protocol = &trial.protocol;
    assert_eq!(protocol.id.to_string(), "nci:NCI-2021-12653");
    assert_eq!(
        protocol
            .secondary_ids
            .first()
            .map(ToString::to_string)
            .as_deref(),
        Some("nct:NCT05136196")
    );
    assert_eq!(protocol.status.as_deref(), Some("Active"));
    assert_eq!(
        protocol.lifecycle_status,
        Some(biodata::TrialLifecycleStatus::Recruiting)
    );
    assert_eq!(&*protocol.phases, &[biodata::TrialPhase::Phase2]);
    assert_eq!(trial.card(false).nct_id.to_string(), "NCT05136196");
    Ok(())
}
