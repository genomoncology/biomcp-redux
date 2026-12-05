use super::salt_base;

#[test]
fn salt_forms_give_their_molecule() {
    assert_eq!(salt_base("IMATINIB MESYLATE"), Some("IMATINIB"));
    assert_eq!(
        salt_base("methylprednisolone sodium succinate"),
        Some("methylprednisolone")
    );
    assert_eq!(salt_base("imatinib"), None);
}

/// A mineral salt's ion is no molecule: potassium chloride widened to potassium found
/// potassium nitrate toothpaste and Lactated Ringer's recalls (1405 review).
#[test]
fn mineral_salts_give_no_molecule() {
    for name in [
        "potassium chloride",
        "sodium chloride",
        "magnesium sulfate",
        "Magnesium sulfate heptahydrate",
        "calcium acetate",
        "zinc sulfate",
        "ferrous sulfate",
        "lithium citrate",
    ] {
        assert_eq!(salt_base(name), None, "{name}");
    }
}
