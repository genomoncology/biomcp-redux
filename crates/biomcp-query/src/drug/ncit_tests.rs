//! Which drugs of a target's page the call for their stages in trials takes.
use super::ncit::stages_call;
use biomcp_types::NcitDrug;

fn drug(name: &str, other_names: &[&str]) -> NcitDrug {
    NcitDrug {
        name: name.into(),
        other_names: other_names.iter().map(|name| (*name).into()).collect(),
        target: Box::default(),
        class: Box::default(),
        id: "C1".parse().unwrap(),
        url: "https://example.org".into(),
    }
}

#[test]
fn a_page_offers_its_first_twenty_drugs_by_names_that_trials_use() {
    let mut rows = vec![
        drug("Autologous mDC3/8-KRAS Vaccine", &[]),
        drug("KRAS G12D Inhibitor HRS-4642", &["HRS-4642"]),
    ];
    rows.extend((1..=19).map(|n| drug(&format!("Drug {n}"), &[])));
    let (names, message) = stages_call(&rows).unwrap();
    assert_eq!(
        (names.len(), names[0], names[19]),
        (20, "HRS-4642", "Drug 19")
    );
    assert!(message.contains("how far the drugs here are"));
    assert!(!message.contains("--limit"));
    assert!(message.ends_with("The call leaves out drugs that NCI only describes."));
    rows.push(drug("Drug 20", &[]));
    let (names, message) = stages_call(&rows).unwrap();
    assert_eq!((names.len(), names[19]), (20, "Drug 19"));
    assert!(message.contains("how far the first 20 drugs here are"));
    assert!(message.contains("use --limit 20: each page then has its own call"));
    assert!(stages_call(&rows[..1]).is_none());
}
