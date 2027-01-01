//! Which DailyMed label sets are the asked product's, for `label` and `label-history` alike.
//! DailyMed tells: its search finds a set by the names of the products inside it, and takes the
//! licence number beside the name.
use super::cber;
use crate::{Ctx, status};
use biodata::{DrugId, Text};
use biomcp_adapters::{
    dailymed::{self, CurrentLabel, Filter},
    purple_book::CberProduct,
};
use biomcp_fetch::{Deadline, RequestError};
use biomcp_types::{Reason, Source, SourceOutcome, SourceStatus};

/// What DailyMed lists for an asked name.
pub(super) enum Sets {
    /// Nothing, under the licence or any name of the product.
    None,
    /// The one set with a product by the asked name.
    One(CurrentLabel),
    /// The sets to choose from.
    Many(Vec<CurrentLabel>),
    /// The sets of a generic name, some of them under other licences.
    Generic(Vec<CurrentLabel>),
    /// The sets of the product's licence, in none of which DailyMed lists a product by its name.
    OtherNames(Vec<CurrentLabel>),
    /// Sets that DailyMed finds by the product's name, none of them under its licence.
    OtherLicences(Vec<CurrentLabel>),
}

/// Why DailyMed's answer is missing.
pub(super) struct Unread {
    pub(super) source: Box<SourceOutcome>,
    pub(super) local: Option<RequestError>,
}

impl Unread {
    /// DailyMed answered without what was needed from it.
    pub(super) fn unlisted() -> Self {
        Self {
            source: Box::new(biomcp_adapters::registry::outcome(
                Source::Dailymed,
                SourceStatus::Failed(Some(Reason::Unavailable)),
            )),
            local: None,
        }
    }
}

/// Whose request a listing is.
#[derive(Clone, Copy)]
pub(super) enum Asker {
    /// A label that openFDA lacks.
    Label,
    /// A label history that Drugs@FDA lacks.
    History,
}

/// DailyMed's current listings within one command.
pub(super) struct Listings<'a> {
    pub(super) cx: &'a Ctx<'a>,
    pub(super) deadline: Deadline<'a>,
    pub(super) asker: Asker,
}

impl Listings<'_> {
    /// Every set a filter finds. A cut or stale page can't show which sets there are.
    pub(super) fn list(&self, filter: Filter<'_>) -> Result<Vec<CurrentLabel>, Unread> {
        let spec = match self.asker {
            Asker::Label => &dailymed::SPEC,
            Asker::History => &dailymed::LABEL_SPEC,
        };
        let leg = self.cx.fetch.leg(spec, self.deadline).fresh(self.cx.fresh);
        let found = match self.asker {
            Asker::Label => super::openfda_label::current(&leg, filter),
            Asker::History => dailymed::current_label(&leg, filter),
        };
        match found {
            Ok(Some(rows)) => {
                drop(leg.finish());
                Ok(rows)
            }
            Ok(None) => {
                drop(leg.finish());
                Err(Unread::unlisted())
            }
            Err(error) => Err(Unread {
                source: Box::new(status::source(Source::Dailymed, leg.finish(), Some(error))),
                local: status::local(error),
            }),
        }
    }

    /// Whether DailyMed's list of the set's products holds the name. An unread list doesn't.
    fn holds(&self, set: &DrugId, asked: &Text) -> bool {
        let leg = self
            .cx
            .fetch
            .leg(&dailymed::LABEL_SPEC, self.deadline)
            .fresh(self.cx.fresh);
        let held = dailymed::set_holds(&leg, set, asked).unwrap_or(false);
        drop(leg.finish());
        held
    }

    /// The sets of a CBER product: by its licence, else by its names. Asked by its proper name,
    /// those of every other product that DailyMed lists under that name too.
    pub(super) fn of_product(
        &self,
        asked: &Text,
        product: &CberProduct,
        bla: &DrugId,
    ) -> Result<Sets, Unread> {
        let names = product
            .label_names()
            .into_iter()
            .map(Text::new)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| Unread::unlisted())?;
        let mut licensed = self.list(Filter::Application(bla))?;
        if product.asked_brand().is_none() && !licensed.is_empty() {
            let own = licensed.len();
            add(&mut licensed, self.list(Filter::Name(asked))?);
            if licensed.len() > own {
                return Ok(Sets::Generic(licensed));
            }
        }
        for name in &names {
            let filter = if licensed.is_empty() {
                Filter::Name(name)
            } else {
                Filter::Named(bla, name)
            };
            let found = self.list(filter)?;
            if found.is_empty() {
                continue;
            }
            return Ok(if licensed.is_empty() {
                Sets::OtherLicences(found)
            } else if product.several_brands() && product.asked_brand().is_some() {
                one_or_many(found)
            } else {
                one_or_many(licensed)
            });
        }
        Ok(if licensed.is_empty() {
            Sets::None
        } else {
            Sets::OtherNames(licensed)
        })
    }

    /// The sets DailyMed finds by a name that no one CBER licence owns, with those of every
    /// licence whose proper name it is. One set opens only when its product list holds the name.
    pub(super) fn of_name(&self, asked: &Text, products: &[CberProduct]) -> Result<Sets, Unread> {
        let mut rows = self.list(Filter::Name(asked))?;
        if products.is_empty() {
            rows = self.branded(asked, rows)?.0;
        }
        for product in products {
            let Some(bla) = cber::application(product, &mut Vec::new()) else {
                continue;
            };
            add(&mut rows, self.list(Filter::Application(&bla))?);
        }
        Ok(match one_or_many(rows) {
            Sets::One(only) if !self.holds(only.setid(), asked) => Sets::Many(vec![only]),
            sets => sets,
        })
    }

    /// The sets a name finds, cut to those titled as that brand unless DailyMed also knows it as
    /// a generic name, and whether any is titled so. A generic name is never one brand's.
    pub(super) fn branded(
        &self,
        asked: &Text,
        mut rows: Vec<CurrentLabel>,
    ) -> Result<(Vec<CurrentLabel>, bool), Unread> {
        let titled =
            |row: &CurrentLabel| dailymed::title_lists_brand(row.title().as_str(), asked.as_str());
        let count = rows.iter().filter(|row| titled(row)).count();
        if count > 0 && count < rows.len() && self.list(Filter::Generic(asked))?.is_empty() {
            rows.retain(titled);
        }
        Ok((rows, count > 0))
    }
}

/// Add the sets not yet among the rows.
fn add(rows: &mut Vec<CurrentLabel>, found: Vec<CurrentLabel>) {
    for row in found {
        if !rows.iter().any(|known| known.setid() == row.setid()) {
            rows.push(row);
        }
    }
}

/// One set opens; several are offered.
pub(super) fn one_or_many(mut rows: Vec<CurrentLabel>) -> Sets {
    match rows.len() {
        0 => Sets::None,
        1 => rows.pop().map_or(Sets::None, Sets::One),
        _ => Sets::Many(rows),
    }
}

/// Say what the offered sets are.
pub(super) fn choice(sets: usize) -> String {
    let noun = if sets == 1 { "label set" } else { "label sets" };
    format!("DailyMed lists {sets} matching {noun}; choose one by set ID.")
}

/// Say that the licence has label sets and that DailyMed lists the asked product in none.
pub(super) fn other_names(product: &CberProduct, sets: usize) -> String {
    format!(
        "DailyMed's label sets under licence BLA{}: {sets}. It lists no product named {} in them, so a set can be another product's label. Each is offered by its title; choose one by set ID.",
        product.number(),
        product.label_names().join(" or "),
    )
}

/// Say that the sets found by the product's name belong to other licences.
pub(super) fn other_licences(product: &CberProduct, sets: usize) -> String {
    format!(
        "DailyMed lists no label set under licence BLA{}. Label sets it finds by the product's name: {sets}. Each can be another product's label and is offered by its title; choose one by set ID.",
        product.number(),
    )
}
