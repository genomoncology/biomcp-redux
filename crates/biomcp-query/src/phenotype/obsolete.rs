//! Preserve obsolete phenotype identity and offer only named replacements.
use crate::{Ctx, Outcome, status};
use biodata::HpId;
use biomcp_adapters::ols;
use biomcp_fetch::Deadline;
use biomcp_types::{
    PhenotypeAncestor, PhenotypeGet, PhenotypeTermCard, Request, Source, SourceNotice, StepKind,
};

pub(super) enum Card<'a> {
    Hpo(&'a HpId),
    Monarch,
}

pub(super) fn card(card: &PhenotypeTermCard) -> Option<Card<'_>> {
    match &card.term {
        biodata::PhenotypeCard::Hpo {
            requested_id,
            returned_id,
            ..
        } if requested_id != returned_id => Some(Card::Hpo(returned_id)),
        biodata::PhenotypeCard::Monarch {
            deprecated: Some(true),
            ..
        } => Some(Card::Monarch),
        _ => None,
    }
}

pub(super) fn monarch(
    cx: &Ctx<'_>,
    deadline: Deadline<'_>,
    q: &PhenotypeGet,
    out: &mut Outcome,
    record: Option<biodata::Text>,
) {
    let leg = cx.fetch.leg(&ols::SPEC, deadline).fresh(cx.fresh);
    let reply = ols::ancestors(&leg, q.id());
    let error = reply.as_ref().err().copied();
    out.sources
        .push(status::source(Source::Ols, leg.finish(), error));
    super::problem(out, Source::Ols, record);
    let ids = match reply {
        Ok(Some(page)) if page.obsolete => {
            out.problems.extend(page.problems);
            ols_ids(out, &page.replaced_by)
        }
        _ => Vec::new(),
    };
    apply(out, q, Source::Monarch, "Monarch", &ids);
}

pub(super) fn ols_ids(out: &mut Outcome, terms: &[PhenotypeAncestor]) -> Vec<HpId> {
    terms
        .iter()
        .filter_map(|term| {
            crate::next::checked(term.id.as_str().parse(), Source::Ols, &mut out.problems)
        })
        .collect()
}

pub(super) fn apply(
    out: &mut Outcome,
    q: &PhenotypeGet,
    source: Source,
    publisher: &str,
    ids: &[HpId],
) {
    let ids: Vec<_> = ids.iter().filter(|id| *id != q.id()).collect();
    let id = q.id();
    let names = ids
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(", ");
    // HPO states no obsolete flag; it serves another term's record for the requested ID.
    let message = if source == Source::Hpo {
        format!("HPO returns {names} when asked for {id}.")
    } else if ids.is_empty() {
        format!("{publisher} marks {id} obsolete. No replacement was available.")
    } else {
        let authority = if source == Source::Monarch {
            "OLS"
        } else {
            publisher
        };
        format!("{publisher} marks {id} obsolete. {authority} names {names} as its replacement.")
    };
    if let Some(report) = out
        .sources
        .iter_mut()
        .find(|report| report.source == source)
    {
        report.notices.push(SourceNotice::RequestGuidance {
            data_date: None,
            message: message.into(),
            retry_after_seconds: None,
        });
    }
    for id in ids {
        let step = crate::next::Step::new(
            StepKind::Disambiguate,
            &[q.source().source()],
            super::run(Request::GetPhenotype(q.with_replacement_id(id.clone()))),
        );
        if !out.next.contains(&step) {
            out.next.push(step);
        }
    }
    status::item(out, true, false, true);
}
