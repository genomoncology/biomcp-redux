//! A brand a record states only with its own name in brackets is searched by the brand alone,
//! unless the bracket also names another drug. Inside test: no recorded drug states such a
//! brand for a case to reach from a command.
use super::resolver::bracketed_brands;
use biodata::Text;

fn texts(names: &[&str]) -> Vec<Text> {
    names.iter().map(|name| Text::new(name).unwrap()).collect()
}

#[test]
fn a_brand_bracketed_with_its_own_drug_is_searched_alone() {
    let names = texts(&[
        "Semaglutide",
        "Ozempic (injectable semaglutide)",
        "Rybelsus (oral semaglutide)",
        "Wegovy",
        "Combo (semaglutide and other)",
        "Other (tirzepatide)",
        "Partial (semaglutides)",
    ]);
    let own = Text::new("Semaglutide").unwrap();
    let brands: Vec<String> = bracketed_brands(&names, Some(&own))
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(brands, ["Ozempic", "Rybelsus"]);
    let own = Text::new("trastuzumab deruxtecan").unwrap();
    let names = texts(&[
        "Enhertu (fam-trastuzumab deruxtecan-nxki)",
        "X (trastuzumab deruxtecan)",
    ]);
    let brands: Vec<String> = bracketed_brands(&names, Some(&own))
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(brands, ["X"]);
}
