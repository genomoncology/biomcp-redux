//! Parse EU QRD Summary of Product Characteristics (SmPC) sections from EMA Product
//! Information PDF text and page or search sections with the same bounds as US labels.
use biodata::{DrugLabelReference, Text};
use biomcp_fetch::{RequestError, bad_reply};
use biomcp_types::{DrugLabelText, Source};
use std::ops::Range;

/// One standard EU QRD SmPC section heading.
#[derive(Clone, Copy, Debug)]
struct QrdSection {
    number: &'static str,
    title: &'static str,
    aliases: &'static [&'static str],
    parent: bool,
}

const QRD_SECTIONS: &[QrdSection] = &[
    QrdSection {
        number: "1",
        title: "NAME OF THE MEDICINAL PRODUCT",
        aliases: &["NAME OF THE MEDICINAL PRODUCT"],
        parent: false,
    },
    QrdSection {
        number: "2",
        title: "QUALITATIVE AND QUANTITATIVE COMPOSITION",
        aliases: &["QUALITATIVE AND QUANTITATIVE COMPOSITION"],
        parent: false,
    },
    QrdSection {
        number: "3",
        title: "PHARMACEUTICAL FORM",
        aliases: &["PHARMACEUTICAL FORM"],
        parent: false,
    },
    QrdSection {
        number: "4",
        title: "CLINICAL PARTICULARS",
        aliases: &["CLINICAL PARTICULARS"],
        parent: true,
    },
    QrdSection {
        number: "4.1",
        title: "Therapeutic indications",
        aliases: &["THERAPEUTIC INDICATIONS"],
        parent: false,
    },
    QrdSection {
        number: "4.2",
        title: "Posology and method of administration",
        aliases: &["POSOLOGY AND METHOD OF ADMINISTRATION"],
        parent: false,
    },
    QrdSection {
        number: "4.3",
        title: "Contraindications",
        aliases: &["CONTRAINDICATIONS"],
        parent: false,
    },
    QrdSection {
        number: "4.4",
        title: "Special warnings and precautions for use",
        aliases: &[
            "SPECIAL WARNINGS AND PRECAUTIONS FOR USE",
            "SPECIAL WARNINGS AND SPECIAL PRECAUTIONS FOR USE",
        ],
        parent: false,
    },
    QrdSection {
        number: "4.5",
        title: "Interaction with other medicinal products and other forms of interaction",
        aliases: &[
            "INTERACTION WITH OTHER MEDICINAL PRODUCTS AND OTHER FORMS OF INTERACTION",
            "INTERACTION WITH OTHER MEDICINAL PRODUCTS",
        ],
        parent: false,
    },
    QrdSection {
        number: "4.6",
        title: "Fertility, pregnancy and lactation",
        aliases: &[
            "FERTILITY, PREGNANCY AND LACTATION",
            "PREGNANCY AND LACTATION",
        ],
        parent: false,
    },
    QrdSection {
        number: "4.7",
        title: "Effects on ability to drive and use machines",
        aliases: &["EFFECTS ON ABILITY TO DRIVE AND USE MACHINES"],
        parent: false,
    },
    QrdSection {
        number: "4.8",
        title: "Undesirable effects",
        aliases: &["UNDESIRABLE EFFECTS"],
        parent: false,
    },
    QrdSection {
        number: "4.9",
        title: "Overdose",
        aliases: &["OVERDOSE"],
        parent: false,
    },
    QrdSection {
        number: "5",
        title: "PHARMACOLOGICAL PROPERTIES",
        aliases: &["PHARMACOLOGICAL PROPERTIES"],
        parent: true,
    },
    QrdSection {
        number: "5.1",
        title: "Pharmacodynamic properties",
        aliases: &["PHARMACODYNAMIC PROPERTIES"],
        parent: false,
    },
    QrdSection {
        number: "5.2",
        title: "Pharmacokinetic properties",
        aliases: &["PHARMACOKINETIC PROPERTIES"],
        parent: false,
    },
    QrdSection {
        number: "5.3",
        title: "Preclinical safety data",
        aliases: &["PRECLINICAL SAFETY DATA"],
        parent: false,
    },
    QrdSection {
        number: "6",
        title: "PHARMACEUTICAL PARTICULARS",
        aliases: &["PHARMACEUTICAL PARTICULARS"],
        parent: true,
    },
    QrdSection {
        number: "6.1",
        title: "List of excipients",
        aliases: &["LIST OF EXCIPIENTS"],
        parent: false,
    },
    QrdSection {
        number: "6.2",
        title: "Incompatibilities",
        aliases: &["INCOMPATIBILITIES"],
        parent: false,
    },
    QrdSection {
        number: "6.3",
        title: "Shelf life",
        aliases: &["SHELF LIFE"],
        parent: false,
    },
    QrdSection {
        number: "6.4",
        title: "Special precautions for storage",
        aliases: &["SPECIAL PRECAUTIONS FOR STORAGE"],
        parent: false,
    },
    QrdSection {
        number: "6.5",
        title: "Nature and contents of container",
        aliases: &["NATURE AND CONTENTS OF CONTAINER"],
        parent: false,
    },
    QrdSection {
        number: "6.6",
        title: "Special precautions for disposal and other handling",
        aliases: &[
            "SPECIAL PRECAUTIONS FOR DISPOSAL AND OTHER HANDLING",
            "SPECIAL PRECAUTIONS FOR DISPOSAL",
            "INSTRUCTIONS FOR USE AND HANDLING",
        ],
        parent: false,
    },
    QrdSection {
        number: "7",
        title: "MARKETING AUTHORISATION HOLDER",
        aliases: &["MARKETING AUTHORISATION HOLDER"],
        parent: false,
    },
    QrdSection {
        number: "8",
        title: "MARKETING AUTHORISATION NUMBER(S)",
        aliases: &[
            "MARKETING AUTHORISATION NUMBER(S)",
            "MARKETING AUTHORISATION NUMBER",
            "MARKETING AUTHORISATION NUMBERS",
        ],
        parent: false,
    },
    QrdSection {
        number: "9",
        title: "DATE OF FIRST AUTHORISATION/RENEWAL OF THE AUTHORISATION",
        aliases: &[
            "DATE OF FIRST AUTHORISATION/RENEWAL OF THE AUTHORISATION",
            "DATE OF FIRST AUTHORISATION / RENEWAL OF THE AUTHORISATION",
            "DATE OF FIRST AUTHORISATION",
        ],
        parent: false,
    },
    QrdSection {
        number: "10",
        title: "DATE OF REVISION OF THE TEXT",
        aliases: &["DATE OF REVISION OF THE TEXT"],
        parent: false,
    },
    QrdSection {
        number: "11",
        title: "DOSIMETRY",
        aliases: &["DOSIMETRY"],
        parent: false,
    },
    QrdSection {
        number: "12",
        title: "INSTRUCTIONS FOR PREPARATION OF RADIOPHARMACEUTICALS",
        aliases: &["INSTRUCTIONS FOR PREPARATION OF RADIOPHARMACEUTICALS"],
        parent: false,
    },
];

/// What kind of EMA document a `--label-section` selector names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Selector<'a> {
    /// Initial summary of opinion (positive or refusal when only one is published).
    Opinion,
    /// Specifically a refusal summary.
    Refusal,
    /// A numbered or named SmPC section (such as `4.4` or `therapeutic_indications`).
    Smpc(&'a str),
}

/// Classify a `--label-section` value for EMA.
pub fn parse_selector(asked: &str) -> Selector<'_> {
    match normalize_words(asked).as_str() {
        "opinion" | "summary of opinion" | "opinion summary" => Selector::Opinion,
        "refusal" | "refusal summary" => Selector::Refusal,
        _ => Selector::Smpc(asked.trim()),
    }
}

/// One parsed SmPC section across all pharmaceutical forms in Annex I.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedSection {
    /// QRD section number (e.g. `4.4`).
    pub number: &'static str,
    /// Standard QRD heading printed in replies (e.g. `4.4 Special warnings and precautions for use`).
    pub heading: String,
    /// One text part per SmPC in Annex I that contains this section.
    pub parts: Vec<String>,
    /// Whether this heading is a top-level parent container (`4`, `5`, or `6`).
    pub parent: bool,
}

/// Parsed Annex I SmPC sections of one EMA Product Information PDF.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ParsedProductInfo {
    /// Sections found in Annex I, in QRD order.
    pub sections: Vec<ParsedSection>,
}

impl ParsedProductInfo {
    /// Headings of every parsed section, in QRD order.
    pub fn headings(&self) -> Vec<String> {
        self.sections.iter().map(|s| s.heading.clone()).collect()
    }

    /// Sections to search on an all-section `--find`: leaf sections, plus any parent container
    /// (`4`, `5`, `6`) whose subsections were not parsed separately.
    pub fn searchable_sections(&self) -> Vec<&ParsedSection> {
        self.sections
            .iter()
            .filter(|section| {
                !section.parent || {
                    let prefix = format!("{}.", section.number);
                    !self
                        .sections
                        .iter()
                        .any(|child| child.number.starts_with(&prefix))
                }
            })
            .collect()
    }

    /// Look up one section by EMA number (such as `4.4`), full heading, or section name.
    pub fn get(&self, asked: &str) -> Option<&ParsedSection> {
        let trimmed = asked.trim();
        let num = trimmed.trim_end_matches('.');
        if let Some(found) = self.sections.iter().find(|s| s.number == num) {
            return Some(found);
        }
        let target = normalize_words(trimmed);
        if target.is_empty() {
            return None;
        }
        self.sections.iter().find(|s| {
            let Some(qrd) = QRD_SECTIONS.iter().find(|q| q.number == s.number) else {
                return false;
            };
            normalize_words(&s.heading) == target
                || normalize_words(qrd.title) == target
                || qrd.aliases.iter().any(|a| normalize_words(a) == target)
        })
    }
}

/// Parse Annex I SmPC sections from extracted Product Information PDF text.
pub fn parse_smpc(raw: &str) -> ParsedProductInfo {
    let cleaned = raw.replace("\r\n", "\n");
    let annex = annex_one(&cleaned);
    let tokens = tokenize(annex);
    let hits = find_headings(annex, &tokens);
    if hits.is_empty() {
        return ParsedProductInfo::default();
    }
    let smpcs = split_smpcs(&hits, annex.len());
    let multi = smpcs.len() > 1;
    let mut by_qrd: Vec<Vec<String>> = vec![Vec::new(); QRD_SECTIONS.len()];
    for smpc in smpcs {
        let product = smpc_product_name(annex, &smpc);
        for (idx, hit) in smpc.hits.iter().enumerate() {
            let end = section_end(&smpc, idx);
            let body = annex.get(hit.body_start..end).unwrap_or_default().trim();
            if body.is_empty() {
                continue;
            }
            let part = if multi && hit.qrd_idx != 0 && !product.is_empty() {
                format!("{product}\n\n{body}")
            } else {
                body.to_owned()
            };
            if let Some(slot) = by_qrd.get_mut(hit.qrd_idx) {
                slot.push(part);
            }
        }
    }
    let sections = QRD_SECTIONS
        .iter()
        .enumerate()
        .filter_map(|(idx, qrd)| {
            let parts = by_qrd.get_mut(idx).map(std::mem::take)?;
            (!parts.is_empty()).then(|| ParsedSection {
                number: qrd.number,
                heading: format!("{} {}", qrd.number, qrd.title),
                parts,
                parent: qrd.parent,
            })
        })
        .collect();
    ParsedProductInfo { sections }
}

/// Page one EMA section or opinion summary using the same fragment size and budget as US labels.
pub fn page_section(
    reference: DrugLabelReference,
    heading: &str,
    parts: &[String],
    offset: u32,
    limit: u32,
    budget: usize,
) -> Result<DrugLabelText, RequestError> {
    crate::openfda_label::page::label_page_parts(
        Source::Ema,
        reference,
        heading,
        parts
            .iter()
            .enumerate()
            .map(|(index, part)| (index, 0, part.as_str())),
        offset,
        limit,
        budget,
    )
}

/// Search one EMA section or opinion summary using the same phrase matching and excerpts as US labels.
pub fn find_in_parts(
    reference: DrugLabelReference,
    heading: &str,
    parts: &[String],
    terms: &[Text],
    budget: usize,
) -> Result<DrugLabelText, RequestError> {
    let bad = || bad_reply(Source::Ema, Some(200));
    let matches =
        crate::openfda_label::excerpts::excerpts(parts, terms, false, budget).map_err(|_| bad())?;
    Ok(DrugLabelText {
        label: reference,
        heading: biodata::DrugLabelHeading::new(heading.parse().map_err(|_| bad())?),
        remaining: None,
        text: "".into(),
        search: Some(matches),
        retrieved: None,
        fragments: Box::default(),
        offset: 0,
        total: None,
    })
}

struct HeadingHit {
    qrd_idx: usize,
    start: usize,
    body_start: usize,
}

struct SmpcRange {
    hits: Vec<HeadingHit>,
    end: usize,
}

fn annex_one(text: &str) -> &str {
    let tokens = tokenize(text);
    let start_tok = find_phrase(
        &tokens,
        text,
        0,
        &["SUMMARY", "OF", "PRODUCT", "CHARACTERISTICS"],
    )
    .or_else(|| find_phrase(&tokens, text, 0, &["ANNEX", "I"]))
    .unwrap_or(0);
    let start_byte = tokens.get(start_tok).map_or(0, |r| r.start);
    let end_tok = annex_title(&tokens, text, start_tok + 1);
    let end_byte = end_tok
        .and_then(|idx| tokens.get(idx))
        .map_or(text.len(), |r| r.start);
    text.get(start_byte..end_byte).unwrap_or(text)
}

/// The next `ANNEX II` or `ANNEX III` title. EMA prints titles in capitals, so a sentence's
/// "see Annex II" does not end Annex I.
fn annex_title(tokens: &[Range<usize>], text: &str, from: usize) -> Option<usize> {
    let word = |idx: usize| tokens.get(idx).and_then(|r| text.get(r.clone()));
    (from..tokens.len())
        .find(|&idx| word(idx) == Some("ANNEX") && matches!(word(idx + 1), Some("II" | "III")))
}

/// Whether the number at `idx` is cited in a sentence ("see section 5.1"), not a heading.
fn cited(tokens: &[Range<usize>], text: &str, idx: usize) -> bool {
    idx.checked_sub(1)
        .and_then(|before| tokens.get(before))
        .and_then(|r| text.get(r.clone()))
        .is_some_and(|word| {
            let word = word.trim_start_matches('(');
            ["section", "sections", "see", "and", "or"]
                .iter()
                .any(|cue| word.eq_ignore_ascii_case(cue))
        })
}

fn tokenize(text: &str) -> Vec<Range<usize>> {
    let mut tokens = Vec::new();
    let mut start = None;
    for (idx, ch) in text.char_indices() {
        if ch.is_whitespace() {
            if let Some(begin) = start.take() {
                tokens.push(begin..idx);
            }
        } else if start.is_none() {
            start = Some(idx);
        }
    }
    if let Some(begin) = start {
        tokens.push(begin..text.len());
    }
    tokens
}

fn find_phrase(tokens: &[Range<usize>], text: &str, from: usize, words: &[&str]) -> Option<usize> {
    if words.is_empty() || tokens.len() < words.len() {
        return None;
    }
    let last = tokens.len().saturating_sub(words.len());
    for idx in from..=last {
        let matched = words.iter().enumerate().all(|(offset, expected)| {
            tokens
                .get(idx + offset)
                .and_then(|r| text.get(r.clone()))
                .is_some_and(|tok| tok.eq_ignore_ascii_case(expected))
        });
        if matched {
            return Some(idx);
        }
    }
    None
}

fn find_headings(text: &str, tokens: &[Range<usize>]) -> Vec<HeadingHit> {
    let mut hits = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        let Some(tok_range) = tokens.get(i) else {
            break;
        };
        let tok = text.get(tok_range.clone()).unwrap_or_default();
        let num = tok.trim_end_matches('.');
        if !cited(tokens, text, i)
            && let Some((qrd_idx, consumed)) = match_qrd_heading(num, tokens, text, i + 1)
        {
            let body_start = tokens.get(i + consumed).map_or(text.len(), |r| r.end);
            hits.push(HeadingHit {
                qrd_idx,
                start: tok_range.start,
                body_start,
            });
            i += 1 + consumed;
        } else {
            i += 1;
        }
    }
    hits
}

fn match_qrd_heading(
    num: &str,
    tokens: &[Range<usize>],
    text: &str,
    title_start: usize,
) -> Option<(usize, usize)> {
    for (qrd_idx, qrd) in QRD_SECTIONS.iter().enumerate() {
        if qrd.number != num {
            continue;
        }
        for alias in qrd.aliases {
            if let Some(consumed) = match_alias(alias, tokens, text, title_start) {
                return Some((qrd_idx, consumed));
            }
        }
    }
    None
}

fn match_alias(alias: &str, tokens: &[Range<usize>], text: &str, start: usize) -> Option<usize> {
    let expected: Vec<&str> = alias.split_whitespace().collect();
    if expected.is_empty() || start + expected.len() > tokens.len() {
        return None;
    }
    for (offset, word) in expected.iter().enumerate() {
        let actual = tokens
            .get(start + offset)
            .and_then(|r| text.get(r.clone()))?;
        if !actual.eq_ignore_ascii_case(word) {
            return None;
        }
    }
    Some(expected.len())
}

fn split_smpcs(hits: &[HeadingHit], text_len: usize) -> Vec<SmpcRange> {
    let mut groups: Vec<Vec<&HeadingHit>> = Vec::new();
    for hit in hits {
        if hit.qrd_idx == 0 || groups.is_empty() {
            groups.push(vec![hit]);
        } else if let Some(last) = groups.last_mut()
            && last.last().is_none_or(|prev| hit.qrd_idx > prev.qrd_idx)
        {
            last.push(hit);
        }
    }
    let starts: Vec<usize> = groups
        .iter()
        .filter_map(|g| g.first().map(|h| h.start))
        .collect();
    groups
        .into_iter()
        .enumerate()
        .map(|(idx, group)| {
            let end = starts.get(idx + 1).copied().unwrap_or(text_len);
            let owned = group
                .into_iter()
                .map(|h| HeadingHit {
                    qrd_idx: h.qrd_idx,
                    start: h.start,
                    body_start: h.body_start,
                })
                .collect();
            SmpcRange { hits: owned, end }
        })
        .collect()
}

fn section_end(smpc: &SmpcRange, idx: usize) -> usize {
    let Some(current) = smpc.hits.get(idx) else {
        return smpc.end;
    };
    let is_parent = QRD_SECTIONS.get(current.qrd_idx).is_some_and(|q| q.parent);
    if is_parent {
        smpc.hits
            .iter()
            .skip(idx + 1)
            .find(|next| {
                QRD_SECTIONS
                    .get(next.qrd_idx)
                    .is_some_and(|q| !q.number.contains('.'))
            })
            .map_or(smpc.end, |next| next.start)
    } else {
        smpc.hits.get(idx + 1).map_or(smpc.end, |next| next.start)
    }
}

fn smpc_product_name(annex: &str, smpc: &SmpcRange) -> String {
    let Some((idx, hit)) = smpc.hits.iter().enumerate().find(|(_, h)| h.qrd_idx == 0) else {
        return String::new();
    };
    let end = section_end(smpc, idx);
    annex
        .get(hit.body_start..end)
        .unwrap_or_default()
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or_default()
        .chars()
        .take(200)
        .collect()
}

fn normalize_words(input: &str) -> String {
    input
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' {
                c.to_ascii_lowercase()
            } else {
                ' '
            }
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_MULTI_SMPC: &str = "\
ANNEX I
SUMMARY OF PRODUCT CHARACTERISTICS
1.
NAME OF THE MEDICINAL PRODUCT
DARZALEX 20 mg/mL concentrate for solution for infusion
4.
CLINICAL PARTICULARS
4.1
Therapeutic indications
IV indication text.
4.4
Special warnings and precautions for use
IV warnings text.
6.
PHARMACEUTICAL PARTICULARS
6.6
Special precautions for disposal and other handling
7. Calculate the dose (mg) and total volume (mL).
7.
MARKETING AUTHORISATION HOLDER
Janssen-Cilag International NV
10.
DATE OF REVISION OF THE TEXT
1.
NAME OF THE MEDICINAL PRODUCT
DARZALEX 1800 mg solution for injection
4.
CLINICAL PARTICULARS
4.1
Therapeutic indications
SC indication text.
5.
PHARMACOLOGICAL PROPERTIES
5.1
Pharmacodynamic properties
Study MMY3019 (CEPHEUS) MRD-negativity 60.9%.
ANNEX II
A. MANUFACTURER
ANNEX III
1.
NAME OF THE MEDICINAL PRODUCT
Should not appear in Annex I.";

    #[test]
    fn parses_multi_smpc_and_ignores_annex_iii_and_numbered_steps() {
        let parsed = parse_smpc(SAMPLE_MULTI_SMPC);
        let s41 = parsed.get("4.1").expect("expected 4.1");
        assert_eq!(s41.parts.len(), 2, "expected both IV and SC parts for 4.1");
        assert!(
            s41.parts[0].contains("IV indication text"),
            "expected IV part text"
        );
        assert!(
            s41.parts[1].contains("DARZALEX 1800 mg solution for injection")
                && s41.parts[1].contains("SC indication text"),
            "expected SC part labelled with product name"
        );
        let s51 = parsed
            .get("pharmacodynamic_properties")
            .expect("expected 5.1 by snake_case name");
        assert!(
            s51.parts[0].contains("MMY3019"),
            "expected CEPHEUS/MMY3019 in 5.1"
        );
        let s66 = parsed.get("6.6").expect("expected 6.6");
        assert!(
            s66.parts[0].contains("7. Calculate the dose"),
            "numbered step inside 6.6 must stay inside 6.6"
        );
        let s7 = parsed.get("7").expect("expected 7");
        assert!(
            s7.parts[0].contains("Janssen-Cilag"),
            "section 7 must match MARKETING AUTHORISATION HOLDER"
        );
        let s1 = parsed.get("1").expect("expected 1");
        assert!(
            !s1.parts.iter().any(|p| p.contains("Should not appear")),
            "Annex III must not bleed into Annex I"
        );
        assert!(
            parsed.get("4.10").is_none(),
            "missing section must return None"
        );
        let searchable: Vec<&str> = parsed
            .searchable_sections()
            .into_iter()
            .map(|s| s.number)
            .collect();
        assert!(
            !searchable.contains(&"4") && searchable.contains(&"4.4"),
            "all-section search should target leaf 4.4 instead of parent container 4"
        );
    }

    #[test]
    fn cited_sections_and_annexes_do_not_start_or_end_text() {
        let parsed = parse_smpc(
            "ANNEX I\nSUMMARY OF PRODUCT CHARACTERISTICS\n\
             1.\nNAME OF THE MEDICINAL PRODUCT\nExample 10 mg tablets\n\
             4.1\nTherapeutic indications\n\
             For adults (see section 5.1 Pharmacodynamic properties and Annex II for conditions).\n\
             4.4\nSpecial warnings and precautions for use\nWarnings text.\n\
             5.1\nPharmacodynamic properties\nTrial text.\nANNEX II\nNot Annex I.",
        );
        let text = |number: &str| {
            parsed
                .get(number)
                .map(|section| section.parts.concat())
                .unwrap_or_default()
        };
        assert!(
            text("4.1").ends_with("Annex II for conditions)."),
            "a cited section or annex must stay inside 4.1"
        );
        assert_eq!(text("4.4"), "Warnings text.", "4.4 must not be skipped");
        assert_eq!(text("5.1"), "Trial text.", "5.1 starts at its own heading");
    }

    #[test]
    fn classifies_opinion_refusal_and_smpc_selectors() {
        assert_eq!(
            parse_selector("summary_of_opinion"),
            Selector::Opinion,
            "summary_of_opinion selector"
        );
        assert_eq!(
            parse_selector("opinion"),
            Selector::Opinion,
            "opinion selector"
        );
        assert_eq!(
            parse_selector("refusal_summary"),
            Selector::Refusal,
            "refusal_summary selector"
        );
        assert_eq!(
            parse_selector("4.4"),
            Selector::Smpc("4.4"),
            "SmPC section number selector"
        );
    }
}
