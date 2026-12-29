//! The closed word lists of a statement about a drug. A word on none of them ends the reading.

/// What a drug is called after its target.
pub(super) const CLASS: &[&str] = &[
    "inhibitor", "degrader", "antibody", "blocker", "antagonist", "agonist", "vaccine", "tcr",
    "car", "protac", "sirna", "oligonucleotide", "adc", "conjugate", "nanobody", "immunotoxin",
];
/// The same for several drugs, which names a class and never one drug.
pub(super) const CLASSES: &[&str] = &[
    "inhibitors", "degraders", "antibodies", "blockers", "antagonists", "agonists", "vaccines",
    "tcrs", "conjugates", "tki", "tkis",
];
/// What may stand between a target and that class.
pub(super) const BETWEEN: &[&str] = &[
    "mutant", "selective", "covalent", "noncovalent", "non", "small", "molecule", "oral",
    "specific", "targeted", "targeting", "directed", "tyrosine", "kinase", "protein",
    "long", "synthetic", "peptide", "autologous", "mrna", "antisense", "dna", "monoclonal",
    "bispecific", "humanized", "human", "fully", "drug", "on", "off", "state", "allele", "multi",
    "pan", "irreversible", "reversible", "allosteric", "potent", "dual", "engineered",
];
/// What only describes a drug, before the words that say what it acts on.
pub(super) const DESCRIBING: &[&str] = &[
    "novel", "new", "first", "in", "class", "best", "next", "third", "second", "fourth",
    "generation", "investigational", "oral", "orally", "available", "bioavailable", "active",
    "administered", "potent", "highly", "selective", "small", "molecule", "molecular", "covalent",
    "non", "noncovalent", "irreversible", "reversible", "allosteric", "pan", "anti", "monoclonal",
    "humanized", "human", "fully", "bispecific", "chimeric", "autologous", "engineered",
    "specific", "dual", "multi", "targeted", "tyrosine", "kinase", "receptor", "recombinant",
    "fc", "brain", "penetrant", "central", "nervous", "system", "cns", "mutant", "and", "wild",
    "type",
];
/// What a drug does to its target.
pub(super) const VERB: &[&str] = &[
    "targets", "inhibits", "binds", "blocks", "degrades", "recognizes", "antagonizes",
    "targeting", "inhibiting", "blocking", "degrading",
];
/// What ties a class to the target after it: "inhibitor of KRAS G12D".
pub(super) const OF: &[&str] = &["of", "against", "targeting", "to", "for"];
/// What may stand between a verb or a class and the target after it.
pub(super) const TOWARDS: &[&str] = &[
    "the", "human", "mutant", "selectively", "specifically", "potently", "covalently", "directly",
    "irreversibly", "reversibly", "strongly", "simultaneously", "multiple", "several",
    "tyrosine", "kinase", "kinases", "including", "and", "to",
];
/// How a sentence goes on after a statement without taking it back. "EGFR inhibitor naive" and
/// "inhibits MET signaling" are something else.
pub(super) const GOES_ON: &[&str] = &[
    "in", "for", "with", "that", "which", "and", "by", "from", "as", "on", "at", "given",
    "developed", "being", "designed", "plus", "combined", "administered", "to", "is", "has",
];

/// Words that can turn a sentence round: earlier treatment, failure, exclusion, a choice.
const DOUBTFUL: &[&str] = &[
    "prior", "after", "naive", "naïve", "or", "not", "no", "without", "refractory", "unlike",
    "instead", "whether", "if", "post",
];
const DOUBTFUL_STEMS: &[&str] = &[
    "previous", "follow", "progress", "fail", "resist", "exclu", "wash", "intoler", "discontinu",
    "stop", "withdraw", "contraindicat", "allerg", "avoid", "prohibit", "relaps", "recurr",
];

/// Words after a description's opening statement that bring in a second drug.
pub(super) const SECOND_DRUG: &[&str] = &["and", "plus", "with", "followed", "then", "alternating"];
/// What stands between two drugs in one name.
pub(super) const DRUG_MARKS: [char; 9] = ['+', '&', ',', ';', '；', '，', '、', '＋', '±'];

pub(super) fn doubtful(word: &str) -> bool {
    DOUBTFUL.contains(&word)
        || word.ends_with("treated")
        || DOUBTFUL_STEMS.iter().any(|stem| word.starts_with(stem))
}

/// A row for several drugs, or for a part of the trial, is not one drug that words can describe.
pub(super) fn several(name: &str) -> bool {
    const JOINS: &[&str] = &[
        "and", "or", "with", "plus", "versus", "vs", "arm", "cohort", "group", "placebo", "sham",
    ];
    name.contains(DRUG_MARKS)
        || name.contains('/')
        || biomcp_types::alphanumeric_words(name).any(|word| {
            let word = word.to_lowercase();
            JOINS.contains(&&*word) || word.starts_with("combin")
        })
}
