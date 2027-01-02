//! Which DailyMed label sets are the asked product's, for `label` and `label-history` alike.
//! A set belongs to a typed name by a licence of FDA's Purple Book, when DailyMed lists in it a
//! product by a name of that licence, or by a product that DailyMed lists in it under that name.
//! DailyMed answers to a licence number with every set that prints it, so the number alone never
//! makes a set the asked product's.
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
pub(super) struct Found {
    /// The one set that is the asked product's own.
    pub(super) open: Option<CurrentLabel>,
    /// The sets to choose from; beside an opened set, the others that belong to the name.
    pub(super) rows: Vec<CurrentLabel>,
    /// What to say about `rows`.
    pub(super) says: String,
    /// Whether a row can be another product's, or the rows aren't all that DailyMed lists.
    pub(super) partial: bool,
    /// The one CBER licence that the name means.
    pub(super) product: Option<CberProduct>,
    /// Whether every set here was found under that licence's number.
    pub(super) numbered: bool,
}

impl Found {
    /// One listed set opens; several are offered.
    pub(super) fn listed(mut rows: Vec<CurrentLabel>) -> Self {
        let open = if rows.len() == 1 { rows.pop() } else { None };
        Self {
            open,
            says: choice(rows.len()),
            rows,
            partial: false,
            product: None,
            numbered: false,
        }
    }
    /// Whether DailyMed lists nothing.
    pub(super) fn is_none(&self) -> bool {
        self.open.is_none() && self.rows.is_empty()
    }
    /// Whether the set is among those found.
    pub(super) fn has(&self, set: &DrugId) -> bool {
        self.open
            .iter()
            .chain(&self.rows)
            .any(|row| row.setid() == set)
    }
    /// The licence as an application number, where every set was found under it.
    pub(super) fn application(&self, problems: &mut Vec<biomcp_types::Problem>) -> Option<DrugId> {
        let product = self.product.as_ref().filter(|_| self.numbered)?;
        cber::application(product, problems)
    }
}

/// "immune globulin" is in the proper names of 40 licences and answers in time at DailyMed's three
/// requests a second, with two or more requests for a licence. "human" (84) and "vaccine" (97)
/// don't: for more licences than this, each is not asked, and the reply says so.
const MOST_LICENCES: usize = 40;

/// How many other sets an opened label names.
const OTHERS: usize = 10;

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
    /// The first page a filter finds, by whole words where it looks for a name, and how many sets
    /// DailyMed says it finds in all when that is more than the page. A stale page can't show
    /// which sets there are.
    fn page(&self, filter: Filter<'_>) -> Result<(Vec<CurrentLabel>, Option<usize>), Unread> {
        let own = matches!(self.asker, Asker::History);
        let spec = if own {
            &dailymed::LABEL_SPEC
        } else {
            &dailymed::SPEC
        };
        let leg = self.cx.fetch.leg(spec, self.deadline).fresh(self.cx.fresh);
        let found = dailymed::first_page(&leg, filter, own);
        let stale = !own && leg.take_report().stale;
        match found {
            Ok(_) if stale => {
                drop(leg.finish());
                Err(Unread::unlisted())
            }
            Ok((mut rows, total)) => {
                drop(leg.finish());
                let more = (total > rows.len()).then_some(total);
                if let Filter::Name(name)
                | Filter::Generic(name)
                | Filter::Brand(name)
                | Filter::Named(_, name) = filter
                {
                    rows.retain(|row| {
                        !dailymed::title_has_only_beginning(row.title().as_str(), name.as_str())
                    });
                }
                Ok((rows, more))
            }
            Err(error) => Err(Unread {
                source: Box::new(status::source(Source::Dailymed, leg.finish(), Some(error))),
                local: status::local(error),
            }),
        }
    }

    /// Every set a filter finds. A cut page can't show which sets there are.
    pub(super) fn list(&self, filter: Filter<'_>) -> Result<Vec<CurrentLabel>, Unread> {
        match self.page(filter)? {
            (rows, None) => Ok(rows),
            _ => Err(Unread::unlisted()),
        }
    }

    /// Whether DailyMed's list of the set's products has one by the name, whole. An unread list
    /// hasn't.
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

    /// A licence's sets, and those of them in which DailyMed lists a product by a name FDA gives
    /// the licence or by the typed name: one request with the number and the name. One brand of a
    /// licence with several confirms by that brand alone, as a set can be another brand's.
    fn confirmed(
        &self,
        product: &CberProduct,
        typed: Option<&Text>,
    ) -> Result<(Vec<CurrentLabel>, Vec<DrugId>), Unread> {
        let bla = cber::application(product, &mut Vec::new()).ok_or_else(Unread::unlisted)?;
        let licensed = self.list(Filter::Application(&bla))?;
        let mut held: Vec<DrugId> = Vec::new();
        let names = product.label_names().into_iter().map(Text::new);
        for name in names.chain(typed.cloned().map(Ok)) {
            if held.len() == licensed.len() {
                break;
            }
            let name = name.map_err(|_| Unread::unlisted())?;
            for row in self.list(Filter::Named(&bla, &name))? {
                if listed(&licensed, &row) && !held.contains(row.setid()) {
                    held.push(row.setid().clone());
                }
            }
        }
        Ok((licensed, held))
    }

    /// The sets of a typed name. One opens only for a whole name: a brand with one confirmed set
    /// of its own licence, a proper name or a product's name in DailyMed to which one set alone
    /// belongs. "None" is said only when the licences, the product names and the plain name search
    /// all have none.
    pub(super) fn of(&self, asked: &Text) -> Result<Found, Unread> {
        let names = cber::label_names(self.cx, asked);
        let (mut own, mut belong, mut unconfirmed) = (Vec::new(), Vec::new(), Vec::new());
        let mut numbers: Vec<DrugId> = Vec::new();
        for product in &names.own {
            let (licensed, held) = self.confirmed(product, None)?;
            let other_brands = !held.is_empty() && product.asked_brand().is_some();
            for row in licensed {
                numbers.push(row.setid().clone());
                if held.contains(row.setid()) {
                    add(&mut own, row);
                } else if other_brands && product.several_brands() {
                    add(&mut belong, row);
                } else {
                    add(&mut unconfirmed, row);
                }
            }
        }
        let mut wide = String::new();
        if names.worded.len() > MOST_LICENCES {
            wide = format!(
                " FDA's Purple Book has this name in the proper names of {} licences, more than are asked one by one, so not every label set is here; name the product.",
                names.worded.len()
            );
        } else {
            for product in &names.worded {
                let (licensed, held) = self.confirmed(product, Some(asked))?;
                for row in licensed {
                    numbers.push(row.setid().clone());
                    if held.contains(row.setid()) {
                        add(&mut belong, row);
                    } else {
                        add(&mut unconfirmed, row);
                    }
                }
            }
        }
        belong.retain(|row| !listed(&own, row));
        let licensed = belong.len();
        let (by_product, total) = self.page(Filter::Brand(asked))?;
        if let Some(total) = total {
            wide = format!(
                "{wide} DailyMed finds {total} label sets by this product name, more than the one page read; name the product."
            );
        }
        for row in by_product {
            if !listed(&own, &row) {
                add(&mut belong, row);
            }
        }
        let product = match (names.own.as_slice(), names.worded.as_slice()) {
            ([only], _) | ([], [only]) => Some(only.clone()),
            _ => None,
        };
        let open = if !names.own.is_empty() {
            if own.len() == 1 { own.pop() } else { None }
        } else if belong.len() != 1 || !wide.is_empty() {
            None
        } else if licensed == 1 {
            // A licence's one set: the typed name has to be its whole proper name.
            if names.proper { belong.pop() } else { None }
        } else if names.worded.is_empty()
            && belong
                .first()
                .is_some_and(|only| self.is(only.setid(), asked))
        {
            // A name the Purple Book lacks: the whole name of a product in the one set.
            belong.pop()
        } else {
            None
        };
        own.append(&mut belong);
        let mut found = Found {
            open,
            says: String::new(),
            rows: own,
            partial: !wide.is_empty(),
            product,
            numbered: false,
        };
        if found.open.is_some() {
            found.says = others(&found.rows, &wide);
        } else if !found.rows.is_empty() {
            found.says = if wide.is_empty() {
                choice(found.rows.len())
            } else {
                format!(
                    "DailyMed's first {} matching label sets are offered; choose one by set ID.{wide}",
                    found.rows.len()
                )
            };
        } else if !unconfirmed.is_empty() {
            let licences = if names.own.is_empty() {
                &names.worded
            } else {
                &names.own
            };
            found.says = format!("{}{wide}", other_names(licences, unconfirmed.len()));
            found.rows = unconfirmed;
            found.partial = true;
        } else {
            self.by_plain_name(asked, &names, &wide, &mut found)?;
        }
        found.numbered = found
            .open
            .iter()
            .chain(&found.rows)
            .all(|row| numbers.contains(row.setid()));
        Ok(found)
    }

    /// The sets that DailyMed's plain search finds, by the typed name and then by the names of its
    /// licences, whose own sets DailyMed lacks. The search also finds a product that only holds
    /// the name as an ingredient, so each set can be another product's.
    fn by_plain_name(
        &self,
        asked: &Text,
        names: &biomcp_adapters::purple_book::LabelNames,
        wide: &str,
        found: &mut Found,
    ) -> Result<(), Unread> {
        let licences: &[CberProduct] = if !names.own.is_empty() {
            &names.own
        } else if names.proper && names.worded.len() <= MOST_LICENCES {
            &names.worded
        } else {
            &[]
        };
        let more = licences
            .iter()
            .flat_map(CberProduct::label_names)
            .map(Text::new);
        for name in std::iter::once(Ok(asked.clone())).chain(more) {
            let name = name.map_err(|_| Unread::unlisted())?;
            let (rows, total) = self.page(Filter::Name(&name))?;
            if rows.is_empty() {
                continue;
            }
            let cut = total.map_or_else(String::new, |total| {
                format!(
                    " DailyMed finds {total} label sets by that name, more than the one page read; name the product."
                )
            });
            found.says = if licences.is_empty() {
                format!("{}{wide}{cut}", by_name_alone(rows.len()))
            } else {
                format!("{}{wide}{cut}", other_licences(licences, rows.len()))
            };
            found.rows = rows;
            found.partial = true;
            return Ok(());
        }
        // The licences that weren't asked one by one can have sets.
        if wide.is_empty() {
            Ok(())
        } else {
            Err(Unread::unlisted())
        }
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

/// Add a set not yet among the rows.
fn add(rows: &mut Vec<CurrentLabel>, row: CurrentLabel) {
    if !listed(rows, &row) {
        rows.push(row);
    }
}

/// Say what the offered sets are.
pub(super) fn choice(sets: usize) -> String {
    let noun = if sets == 1 { "label set" } else { "label sets" };
    format!("DailyMed lists {sets} matching {noun}; choose one by set ID.")
}

/// A set's title up to its first parenthesis, with its set ID.
fn short(row: &CurrentLabel) -> String {
    let title = row.title().as_str();
    let name = title.split_once(" (").map_or(title, |(name, _)| name);
    format!("{} ({})", name.trim(), row.setid())
}

/// Name the other sets beside the one opened: those of its licence under another brand, and those
/// in which DailyMed lists a product by the asked name.
fn others(rows: &[CurrentLabel], wide: &str) -> String {
    if rows.is_empty() {
        return String::new();
    }
    let named: Vec<String> = rows.iter().take(OTHERS).map(short).collect();
    let more = match rows.len().saturating_sub(OTHERS) {
        0 => String::new(),
        more => format!(", and {more} more"),
    };
    format!(
        "This is the one label set under the asked brand's own licence that DailyMed lists by its name. Other label sets under that licence or with a product by that name: {}{more}.{wide}",
        named.join("; ")
    )
}

/// The opened label's other sets that a reply offers as next steps.
pub(super) fn offered(rows: &[CurrentLabel]) -> &[CurrentLabel] {
    rows.get(..OTHERS).unwrap_or(rows)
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

/// Say that the sets were found by the name alone, which an ingredient can have.
fn by_name_alone(sets: usize) -> String {
    format!(
        "DailyMed's label sets found by that name: {sets}. It lists no product by that name in them, so a set can be another product's label. Each is offered by its title; choose one by set ID."
    )
}
