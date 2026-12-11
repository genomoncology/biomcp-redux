//! Short capital abbreviations a source states for a drug, measured in PubMed, to keep one that
//! mostly names something else out of a drug search (1465).
//!
//! MyChem states "ABC" for abacavir and "MPH" for methylphenidate. PubMed matches such a name as
//! written, in every field: "ABC" is in 81,956 articles, only 546 of which also name abacavir,
//! so an article search for abacavir counted mostly other things and said complete. Other
//! abbreviations mostly name their drug: 15,577 of the 17,765 articles holding "MTX" also name
//! methotrexate. No property of the letters tells the two apart, so the split is measured.
//!
//! A name of two to four capital letters and nothing else is searched only when PubMed measured
//! it mostly naming the drug: more than half the articles holding it also name the drug, and the
//! record states that drug's name too. Every other such name is left out, so an abbreviation not
//! yet measured costs some articles that use only it, never a reply counting another meaning.
//! The typed name and the record's own main and official names are always searched.
//!
//! Counts are PubMed E-utilities `esearch` totals of 2026-12-10 for `"ABBREVIATION"[All Fields]`
//! (`alone`) and `"ABBREVIATION"[All Fields] AND "DRUG"[All Fields]` (`both`). The rows are every
//! abbreviation of two to four capital letters a finished lookup stated for the 254 drug names
//! of the 1442 and 1451 reviews' sweeps. A new row is measured the same way.

/// One abbreviation's PubMed counts, alone and together with the drug it was measured against.
struct Measured {
    abbreviation: &'static str,
    drug: &'static str,
    alone: u32,
    both: u32,
}

const fn row(abbreviation: &'static str, drug: &'static str, alone: u32, both: u32) -> Measured {
    Measured {
        abbreviation,
        drug,
        alone,
        both,
    }
}

const MEASURED: &[Measured] = &[
    row("ABC", "abacavir", 81_956, 546),
    row("APAP", "acetaminophen", 4_515, 3_791),
    row("ASA", "aspirin", 47_392, 4_837),
    row("BCNU", "carmustine", 2_955, 2_205),
    row("BTZ", "bortezomib", 1_016, 645),
    row("CCNU", "lomustine", 3_745, 1_011),
    row("CINU", "lomustine", 21, 0),
    row("CPFX", "ciprofloxacin", 310, 281),
    row("DPA", "valproic acid", 6_571, 88),
    row("FF", "fluticasone furoate", 28_997, 376),
    row("HCTZ", "hydrochlorothiazide", 1_312, 1_290),
    row("MFF", "melphalan flufenamide", 1_430, 0),
    row("MPH", "methylphenidate", 13_241, 2_139),
    row("MTX", "methotrexate", 17_765, 15_577),
    row("NIVO", "nivolumab", 518, 356),
    row("OFLX", "ofloxacin", 353, 315),
    row("OFX", "ofloxacin", 448, 367),
    row("OMEP", "omeprazole", 37, 11),
    row("TG", "thioguanine", 102_142, 660),
    row("TMZ", "temozolomide", 5_900, 5_192),
    row("VPA", "valproic acid", 8_403, 6_329),
];

/// Why a source-stated name is left out as an abbreviation, or `None` when it is no abbreviation
/// or PubMed measured it mostly naming a drug whose name is among `stated` (lowercase names).
pub(super) fn left_out(
    name: &str,
    stated: &std::collections::BTreeSet<String>,
) -> Option<&'static str> {
    let abbreviation =
        (2..=4).contains(&name.len()) && name.bytes().all(|byte| byte.is_ascii_uppercase());
    if !abbreviation {
        return None;
    }
    let measured: Vec<_> = MEASURED
        .iter()
        .filter(|row| row.abbreviation == name && stated.contains(row.drug))
        .collect();
    if measured.is_empty() {
        Some("unmeasured abbreviation")
    } else if measured
        .iter()
        .any(|row| u64::from(row.both) * 2 > u64::from(row.alone))
    {
        None
    } else {
        Some("abbreviation mostly of other things")
    }
}
