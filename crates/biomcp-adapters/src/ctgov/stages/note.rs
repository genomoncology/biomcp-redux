//! What a row says in words, and the order of phases and statuses.
use super::NciNames;

/// What a row's trials come to, for its note.
pub(super) struct NoteCtx<'a> {
    pub(super) unread: bool,
    pub(super) nci: &'a NciNames,
    pub(super) trials: u64,
    pub(super) withdrawn: u64,
    /// The trial shown is withdrawn.
    pub(super) shows_withdrawn: bool,
    /// Every trial that names the drug is withdrawn.
    pub(super) only_withdrawn: bool,
    pub(super) has_unsettled: bool,
    pub(super) background: u64,
    pub(super) comparator: u64,
    pub(super) group_matched: u64,
    /// Trials that name the drug only by a code were left out.
    pub(super) left_out: bool,
}

pub(super) fn build_note(ctx: &NoteCtx<'_>) -> Option<Box<str>> {
    let names = match ctx.nci {
        NciNames::NotAsked | NciNames::Found(_) => None,
        NciNames::Unread => Some(
            "NCI Thesaurus could not be read, so only the names you gave were searched; trials \
             under other names may be missing.",
        ),
        NciNames::NoEntry => Some(
            "NCI Thesaurus has no single entry for this name, so only the names you gave were \
             searched. For a brand, add its generic name: name|generic name.",
        ),
    };
    let left_out = (ctx.left_out && ctx.trials == 0)
        .then_some("Trials that give only its code were left out; see trials_only_by_code.");
    let said: Vec<_> = trials_note(ctx)
        .into_iter()
        .chain(left_out.map(Into::into))
        .chain(names.map(Into::into))
        .collect();
    (!said.is_empty()).then(|| said.join(" ").into())
}

fn trials_note(ctx: &NoteCtx<'_>) -> Option<String> {
    let note = if ctx.unread {
        "ClinicalTrials.gov page could not be read; trials for this drug may be missing."
    } else if ctx.trials > 0 {
        return None;
    } else if ctx.shows_withdrawn {
        return Some(format!(
            "Only withdrawn trials test this drug (withdrawn: {}); withdrawn trials never enrolled \
             participants and are not counted in trials.",
            ctx.withdrawn
        ));
    } else if ctx.only_withdrawn {
        "Only withdrawn trials mention this drug; withdrawn trials never enrolled participants."
    } else if ctx.has_unsettled {
        "No trial settled as testing this drug; see unsettled_higher_phase."
    } else if ctx.background > 0 || ctx.comparator > 0 {
        let roles = [
            ("background", ctx.background),
            ("comparator", ctx.comparator),
        ];
        let roles: Vec<_> = roles
            .iter()
            .filter(|(_, count)| *count > 0)
            .map(|(role, count)| format!("{role}: {count}"))
            .collect();
        return Some(format!(
            "Matched only as background or comparator ({}); no trial tests this drug.",
            roles.join(", ")
        ));
    } else if ctx.group_matched == 0 {
        "ClinicalTrials.gov returned no trial for this drug."
    } else {
        "No trial lists this drug among its interventions."
    };
    Some(note.into())
}

pub(super) fn phase_info(phases: &[Box<str>]) -> (u8, Box<str>) {
    let has = |label: &str| phases.iter().any(|p| p.as_ref() == label);
    if has("PHASE4") {
        return if has("PHASE3") {
            (7, "Phase 3/4".into())
        } else {
            (8, "Phase 4".into())
        };
    }
    if has("PHASE3") && has("PHASE2") {
        return (5, "Phase 2/3".into());
    }
    if has("PHASE3") {
        return (6, "Phase 3".into());
    }
    if has("PHASE2") && has("PHASE1") {
        return (3, "Phase 1/2".into());
    }
    if has("PHASE2") {
        return (4, "Phase 2".into());
    }
    if has("PHASE1") {
        return (2, "Phase 1".into());
    }
    if has("EARLY_PHASE1") {
        return (1, "Early phase 1".into());
    }
    let unknown: Vec<&str> = phases
        .iter()
        .map(AsRef::as_ref)
        .filter(|p| !p.is_empty() && *p != "NA")
        .collect();
    if unknown.is_empty() {
        (0, "No phase given".into())
    } else {
        (0, unknown.join("/").into())
    }
}

pub(super) fn is_open_status(status: &str) -> bool {
    matches!(
        status,
        "RECRUITING" | "NOT_YET_RECRUITING" | "ACTIVE_NOT_RECRUITING" | "ENROLLING_BY_INVITATION"
    )
}

pub(super) fn status_order(status: Option<&str>) -> u8 {
    match status {
        Some("RECRUITING") => 6,
        Some("ACTIVE_NOT_RECRUITING") => 5,
        Some("ENROLLING_BY_INVITATION") => 4,
        Some("NOT_YET_RECRUITING") => 3,
        Some("COMPLETED") => 2,
        Some("WITHDRAWN") => 0,
        _ => 1,
    }
}
