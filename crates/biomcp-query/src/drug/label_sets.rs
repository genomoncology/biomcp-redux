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
    /// The sets of several licences with the asked name, the last ones of licences in whose sets
    /// DailyMed lists no product by it, and how many those are.
    Mixed(Vec<CurrentLabel>, usize),
    /// The sets of the licences with the name, in none of which DailyMed lists a product by its name.
    OtherNames(Vec<CurrentLabel>),
    /// Sets that DailyMed finds by the product's name, none of them under its licence.
    OtherLicences(Vec<CurrentLabel>),
}

impl Sets {
    /// Whether the set is among those found.
    pub(super) fn has(&self, set: &DrugId) -> bool {
        match self {
            Self::None => false,
            Self::One(only) => only.setid() == set,
            Self::Many(rows)
            | Self::Mixed(rows, _)
            | Self::OtherNames(rows)
            | Self::OtherLicences(rows) => rows.iter().any(|row| row.setid() == set),
        }
    }
}

/// DailyMed answers three requests a second. A name of more licences than it can answer for in
/// time, as "vaccine", gets what DailyMed's own search lists.
const MOST_LICENCES: usize = 40;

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
    /// Every set a filter finds, by whole words where it looks for a name. A cut or stale page
    /// can't show which sets there are.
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
            Ok(Some(mut rows)) => {
                drop(leg.finish());
                if let Filter::Name(name) | Filter::Generic(name) | Filter::Named(_, name) = filter
                {
                    rows.retain(|row| {
                        !dailymed::title_has_only_beginning(row.title().as_str(), name.as_str())
                    });
                }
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

    /// Whether DailyMed's list of the set's products has one by the name. An unread list hasn't.
    fn is(&self, set: &DrugId, asked: &Text) -> bool {
        let leg = self
            .cx
            .fetch
            .leg(&dailymed::LABEL_SPEC, self.deadline)
            .fresh(self.cx.fresh);
        let held = dailymed::set_is(&leg, set, asked).unwrap_or(false);
        drop(leg.finish());
        held
    }

    /// The sets of a CBER product: by its licence, else by its names.
    pub(super) fn of_product(&self, product: &CberProduct, bla: &DrugId) -> Result<Sets, Unread> {
        let licensed = self.list(Filter::Application(bla))?;
        let found = self.by_names(product, (!licensed.is_empty()).then_some(bla))?;
        Ok(match (licensed.is_empty(), found.is_empty()) {
            (true, true) => Sets::None,
            (true, false) => Sets::OtherLicences(found),
            (false, true) => Sets::OtherNames(licensed),
            _ if product.several_brands() && product.asked_brand().is_some() => one_or_many(found),
            _ => one_or_many(licensed),
        })
    }

    /// What the first of the product's names finds, under its licence or anywhere.
    fn by_names(
        &self,
        product: &CberProduct,
        bla: Option<&DrugId>,
    ) -> Result<Vec<CurrentLabel>, Unread> {
        for name in product.label_names() {
            let name = Text::new(name).map_err(|_| Unread::unlisted())?;
            let found = self.list(match bla {
                Some(bla) => Filter::Named(bla, &name),
                None => Filter::Name(&name),
            })?;
            if !found.is_empty() {
                return Ok(found);
            }
        }
        Ok(Vec::new())
    }

    /// The sets of a typed name: those of the CBER licences whose product it means, as the Purple
    /// Book states them. An ingredient of another product doesn't make that product a match.
    pub(super) fn of_name(&self, asked: &Text, products: &[CberProduct]) -> Result<Sets, Unread> {
        match products {
            [] => self.unlicensed(asked),
            [only] => {
                let bla = cber::application(only, &mut Vec::new()).ok_or_else(Unread::unlisted)?;
                self.of_product(only, &bla)
            }
            many if many.len() > MOST_LICENCES => self.unlicensed(asked),
            many => self.of_licences(asked, many),
        }
    }

    fn of_licences(&self, asked: &Text, products: &[CberProduct]) -> Result<Sets, Unread> {
        let found = self.list(Filter::Name(asked))?;
        let (mut rows, mut unnamed) = (Vec::new(), Vec::new());
        for product in products {
            let bla = cber::application(product, &mut Vec::new()).ok_or_else(Unread::unlisted)?;
            let licensed = self.list(Filter::Application(&bla))?;
            if licensed.is_empty() {
                continue;
            }
            let named = licensed.iter().any(|row| listed(&found, row))
                || !self.by_names(product, Some(&bla))?.is_empty();
            add(if named { &mut rows } else { &mut unnamed }, licensed);
        }
        unnamed.retain(|row| !listed(&rows, row));
        Ok(if rows.is_empty() && !unnamed.is_empty() {
            Sets::OtherNames(unnamed)
        } else if !unnamed.is_empty() {
            let count = unnamed.len();
            rows.append(&mut unnamed);
            Sets::Mixed(rows, count)
        } else if rows.is_empty() && !found.is_empty() {
            Sets::OtherLicences(found)
        } else {
            one_or_many(rows)
        })
    }

    /// The sets DailyMed finds by a name that the Purple Book doesn't hold. One set opens only
    /// when a product in it has the name.
    fn unlicensed(&self, asked: &Text) -> Result<Sets, Unread> {
        let rows = self.list(Filter::Name(asked))?;
        Ok(match one_or_many(self.branded(asked, rows)?.0) {
            Sets::One(only) if !self.is(only.setid(), asked) => Sets::Mixed(vec![only], 1),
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

fn listed(rows: &[CurrentLabel], set: &CurrentLabel) -> bool {
    rows.iter().any(|row| row.setid() == set.setid())
}

/// Add the sets not yet among the rows.
fn add(rows: &mut Vec<CurrentLabel>, found: Vec<CurrentLabel>) {
    for row in found {
        if !listed(rows, &row) {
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

/// Say that the licences have label sets and that DailyMed lists the asked product in none.
fn other_names(products: &[CberProduct], sets: usize) -> String {
    let mut names: Vec<&str> = products.iter().flat_map(CberProduct::label_names).collect();
    names.sort_unstable();
    names.dedup();
    format!(
        "DailyMed's label sets under licence {}: {sets}. It lists no product named {} in them, so a set can be another product's label. Each is offered by its title; choose one by set ID.",
        licences(products),
        names.join(" or "),
    )
}

fn licences(products: &[CberProduct]) -> String {
    let numbers: Vec<String> = products
        .iter()
        .map(|product| format!("BLA{}", product.number()))
        .collect();
    numbers.join(" or ")
}

/// Say that the sets found by the product's name belong to other licences.
fn other_licences(products: &[CberProduct], sets: usize) -> String {
    format!(
        "DailyMed lists no label set under licence {}. Label sets it finds by the product's name: {sets}. Each can be another product's label and is offered by its title; choose one by set ID.",
        licences(products),
    )
}

/// Say that the last of the offered sets, or all, can be another product's.
fn some_named(sets: usize, unnamed: usize) -> String {
    if sets == unnamed {
        return format!(
            "DailyMed's label sets found by that name: {sets}. It lists no product by that name in them, so a set can be another product's label. Each is offered by its title; choose one by set ID."
        );
    }
    format!(
        "{} DailyMed lists no product by that name in the last {unnamed}, so those can be another product's labels.",
        choice(sets)
    )
}

/// The offered sets, what to say about them, and whether one can be another product's.
pub(super) fn offer(sets: Sets, products: &[CberProduct]) -> (Vec<CurrentLabel>, String, bool) {
    match sets {
        Sets::Mixed(rows, unnamed) => {
            let says = some_named(rows.len(), unnamed);
            (rows, says, true)
        }
        Sets::OtherNames(rows) => {
            let says = other_names(products, rows.len());
            (rows, says, true)
        }
        Sets::OtherLicences(rows) => {
            let says = other_licences(products, rows.len());
            (rows, says, true)
        }
        Sets::Many(rows) => {
            let says = choice(rows.len());
            (rows, says, false)
        }
        Sets::One(only) => (vec![only], choice(1), false),
        Sets::None => (Vec::new(), choice(0), false),
    }
}
