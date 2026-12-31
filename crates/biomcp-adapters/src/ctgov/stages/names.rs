//! Normalize registered ClinicalTrials.gov intervention names while keeping distinct product
//! formulations (such as liposomal or pegylated forms) and doses intact.
use super::split::split_combo;
use crate::ncit::joined_name;
use biomcp_types::{DrugNameMatch, alphanumeric_words, biologic_suffix_base};
use std::collections::BTreeSet;

/// Words of a product form that makes another drug of the same substance, as liposomal irinotecan
/// is. They are never stripped, and a name that holds one isn't taken apart.
const PRODUCT_FORM_WORDS: &str =
    "liposomal liposome nanoliposomal encapsulated pegylated bound nanoparticle nab lipid";

pub(super) fn is_product_form(word: &str) -> bool {
    is_word(word, PRODUCT_FORM_WORDS)
}

const ROUTE_PREFIXES: &str = "oral iv intravenous subcutaneous sc im intramuscular topical intratumoral intradermal \
    intrathecal intraperitoneal inhaled ophthalmic";

const FORM_WORDS: &str = "tablet tablets capsule capsules injection injectable infusion solution suspension powder \
    granules oral iv intravenous subcutaneous sc im intramuscular topical cream gel ointment \
    patch spray drops concentrate lyophilized coated film-coated chewable monotherapy for of \
    film hydrate enteric sterile aqueous emulsion vial vials syringe pill pills caplet caplets \
    lozenge lozenges syrup liquid foam lotion ophthalmic otic nasal rectal vaginal transdermal \
    buccal sublingual intratumoral intradermal intrathecal intraperitoneal escalation expansion \
    dose regimen recommended rde rp2d phase part cohort schedule daily weekly vaccine cells \
    tcr-t";

const DOSE_UNITS: &str = "mg mcg ug µg g ml iu % mg/kg mg/m2 bid qd tid qid q2w q3w q4w qw po";

const ATTACHED_UNITS: &[&str] = &[
    "mg/kg", "mg/m2", "mcg", "mg", "ug", "µg", "ml", "iu", "g", "%",
];

/// Placebo or sham interventions never match an active drug.
pub(super) fn is_placebo(text: &str) -> bool {
    alphanumeric_words(text)
        .any(|word| word.eq_ignore_ascii_case("placebo") || word.eq_ignore_ascii_case("sham"))
}

/// Strip leading route words and trailing salt/packaging/dose words from one intervention name.
pub(super) fn strip_affixes(text: &str) -> String {
    let cleaned = clean(text);
    let trimmed = strip_hyphen_dose(&cleaned);
    let mut words: Vec<&str> = trimmed.split_whitespace().collect();
    while words.len() > 1 && words.first().is_some_and(|w| is_word(w, ROUTE_PREFIXES)) {
        words.remove(0);
    }
    while words.len() > 1 {
        let Some(&last) = words.last() else { break };
        let bare = last.trim_matches(|c: char| matches!(c, '.' | ',' | ';' | ':'));
        if is_salt_or_form(bare) || is_attached_dose(bare) {
            words.pop();
        } else if is_word(bare, DOSE_UNITS) {
            words.pop();
            if words.len() > 1
                && words.last().is_some_and(|prev| {
                    is_dose_number(prev.trim_matches(|c: char| matches!(c, '.' | ',' | ';' | ':')))
                })
            {
                words.pop();
            }
        } else {
            break;
        }
    }
    let joined = words.join(" ");
    DrugNameMatch::salt_base(&joined)
        .map(str::to_owned)
        .unwrap_or(joined)
}

/// True when a split piece holds only dosage, route, or packaging tokens and no drug name.
pub(super) fn is_non_drug_piece(piece: &str) -> bool {
    let cleaned = clean(piece);
    if cleaned.is_empty() {
        return true;
    }
    cleaned.split_whitespace().all(|raw| {
        let bare = raw.trim_matches(|c: char| matches!(c, '.' | ',' | ';' | ':' | '(' | ')'));
        bare.is_empty()
            || is_dose_number(bare)
            || is_attached_dose(bare)
            || is_word(bare, DOSE_UNITS)
            || is_salt_or_form(bare)
    })
}

/// Every spelling under which one unsplit name of a trial's intervention may be a drug's: whole, by
/// its part before or in parentheses, and without form, dose, biologic suffix and conjugate prefix.
pub(super) fn single_keys(text: &str) -> BTreeSet<String> {
    let mut keys = BTreeSet::new();
    let cleaned = clean(text);
    add_form(&cleaned, true, &mut keys);
    if let Some((left, right)) = cleaned.split_once(':') {
        add_form(left, true, &mut keys);
        add_form(right, true, &mut keys);
    }
    if let Some((before, _)) = cleaned.split_once('(') {
        add_form(before, true, &mut keys);
    }
    for inner in parenthesized(&cleaned) {
        add_form(inner, true, &mut keys);
        for piece in split_combo(inner).iter().filter(|piece| !is_placebo(piece)) {
            add_form(piece, true, &mut keys);
        }
    }
    keys.remove("");
    keys
}

/// `single_keys` of a name and, if it is a combination, of each of its pieces.
pub(super) fn candidate_keys(text: &str) -> BTreeSet<String> {
    let mut keys = single_keys(text);
    let pieces = split_combo(text);
    if pieces.len() > 1 {
        for piece in pieces.iter().filter(|piece| !is_placebo(piece)) {
            keys.extend(single_keys(piece));
        }
    }
    keys
}

/// The spellings of an asked drug's own name. One with a biologic suffix is that product only.
pub(super) fn asked_keys(name: &str, strip_biologic: bool) -> BTreeSet<String> {
    let mut keys = BTreeSet::new();
    let cleaned = clean(name);
    add_form(&cleaned, strip_biologic, &mut keys);
    if let Some((before, _)) = cleaned.split_once('(') {
        add_form(before, strip_biologic, &mut keys);
    }
    keys.remove("");
    keys
}

fn add_form(text: &str, strip_biologic: bool, keys: &mut BTreeSet<String>) {
    let trimmed = text.trim().trim_end_matches('.').trim();
    for form in [trimmed, &strip_affixes(trimmed)] {
        keys.insert(joined_name(form));
        if strip_biologic {
            add_biologic_variants(form, keys);
        }
    }
}

fn add_biologic_variants(text: &str, keys: &mut BTreeSet<String>) {
    if let Some(base) = biologic_suffix_base(text) {
        keys.insert(joined_name(base));
        if let Some(unprefixed) = strip_adc_prefix(base) {
            keys.insert(joined_name(unprefixed));
        }
    }
    if let Some(unprefixed) = strip_adc_prefix(text) {
        keys.insert(joined_name(unprefixed));
    }
}

/// "ado-trastuzumab emtansine" is trastuzumab emtansine, but "ado-trastuzumab" isn't trastuzumab.
fn strip_adc_prefix(text: &str) -> Option<&str> {
    let (prefix, rest) = text.split_once('-')?;
    let conjugate = ["ado", "fam"]
        .iter()
        .any(|p| p.eq_ignore_ascii_case(prefix));
    (conjugate && rest.trim().contains(' ')).then_some(rest)
}

fn clean(text: &str) -> String {
    text.replace(['®', '™'], "")
        .replace('（', "(")
        .replace('）', ")")
        .trim()
        .trim_end_matches('.')
        .trim()
        .to_owned()
}

fn strip_hyphen_dose(text: &str) -> &str {
    let lower = text.to_ascii_lowercase();
    if let Some(at) = lower.find("-recommended ")
        && let Some(head) = text.get(..at)
    {
        return head.trim_end();
    }
    if let Some((head, tail)) = text.rsplit_once('-')
        && !head.trim().is_empty()
        && is_attached_dose(tail.trim())
    {
        return head.trim_end();
    }
    text
}

fn is_salt_or_form(word: &str) -> bool {
    is_word(word, FORM_WORDS)
        || DrugNameMatch::SALT_OR_ESTER_WORDS
            .iter()
            .any(|salt| salt.eq_ignore_ascii_case(word))
}

/// Whether a word is on a list whose words stand apart by spaces.
pub(super) fn is_word(word: &str, list: &str) -> bool {
    let lower = word.to_lowercase();
    list.split(' ').any(|item| item == lower)
}

pub(super) fn is_attached_dose(word: &str) -> bool {
    let lower = word.to_ascii_lowercase();
    ATTACHED_UNITS.iter().any(|unit| {
        lower
            .strip_suffix(unit)
            .is_some_and(|prefix| !prefix.is_empty() && is_dose_number(prefix))
    })
}

pub(super) fn is_dose_number(word: &str) -> bool {
    let mut digits = false;
    for ch in word.chars() {
        if ch.is_ascii_digit() {
            digits = true;
        } else if !matches!(ch, '.' | '/' | ',') {
            return false;
        }
    }
    digits
}

fn parenthesized(text: &str) -> Vec<&str> {
    let (mut out, mut rest) = (Vec::new(), text);
    while let Some((_, after_open)) = rest.split_once('(') {
        let Some((inner, after_close)) = after_open.split_once(')') else {
            break;
        };
        if !inner.contains('(') {
            out.push(inner);
        }
        rest = after_close;
    }
    out
}
