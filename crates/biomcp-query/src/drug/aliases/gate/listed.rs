//! EMA's own row for a brand states its active substances (1756). Kaftrio, Teysuno and Phesgo
//! are each several substances in one medicine, which EMA's list of medicines names in the
//! brand's row; FDA's listing knows no product of the first two, and a MyChem product row names
//! no substance. Only a `get drug` at the default source asks, and only where nothing opened,
//! a product row opened, or a record opened under a name that is not its own and FDA's listing
//! is silent.
use super::{Basis, Name};
use crate::{Ctx, Outcome, status};
use biodata::Text;
use biomcp_types::{Source, SourceOutcome, SourceState};

/// What EMA's list says of a brand: its several substances, or that the list could not be read.
#[derive(Clone)]
pub(in crate::drug) struct Listed {
    name: Name,
    row: SourceOutcome,
    problems: Vec<biomcp_types::Problem>,
}

impl Listed {
    /// The first substance EMA prints, when the list was read.
    pub(in crate::drug) fn first(&self) -> Option<&str> {
        self.name.ingredients.first().map(String::as_str)
    }

    /// Every substance, as "a, b and c".
    pub(in crate::drug) fn list(&self) -> String {
        crate::drug::resolve::listed(&self.name.ingredients)
    }

    /// Whether the list could not be read, so it has not said the brand is one substance.
    pub(in crate::drug) fn unread(&self) -> bool {
        self.name.basis == Basis::EmaUnread
    }

    /// Carry the statement on a reply, where the gate reads it for the notice and the calls.
    pub(in crate::drug) fn attach(self, out: &mut Outcome) {
        out.drug_names.insert(0, self.name);
        if !out.sources.iter().any(|row| row.source == Source::Ema) {
            out.sources.push(self.row);
        }
        status::append(&mut out.problems, self.problems);
    }

    /// The statement as the gate's name and the read behind it.
    pub(super) fn into_name(self) -> (Name, SourceOutcome, Vec<biomcp_types::Problem>) {
        (self.name, self.row, self.problems)
    }
}

/// Read EMA's row for the typed brand. `None` when the list was read and gives the brand no
/// several substances, or when the caller disabled EMA.
pub(in crate::drug) fn ema(cx: &Ctx<'_>, input: &Text) -> Option<Listed> {
    if cx.fetch.disabled(Source::Ema) {
        return None;
    }
    let command = cx.fetch.command_deadline(cx.budget);
    let leg = cx
        .fetch
        .leg(&biomcp_adapters::ema::SPEC, command.deadline())
        .fresh(cx.fresh);
    let result = biomcp_adapters::ema::brand_substances(&leg, input.as_str());
    let remaining = leg.command_remaining();
    let error = result.as_ref().err().copied();
    let row = status::source(Source::Ema, leg.finish(), error);
    command.finish(remaining);
    let read = result.ok().filter(|_| row.state == SourceState::Ok);
    let Some(mapped) = read else {
        return Some(Listed {
            name: Name::new(input, Basis::EmaUnread, Vec::new()),
            row,
            problems: Vec::new(),
        });
    };
    let substances = mapped.value?;
    Some(Listed {
        name: Name::new(
            input,
            Basis::Ema,
            substances.iter().map(ToString::to_string).collect(),
        ),
        row,
        problems: mapped.problems,
    })
}
