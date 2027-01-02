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
    purple_book::{CberProduct, LabelNames},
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

/// A command has 20 seconds and DailyMed takes three requests a second, so about 60 requests; a
/// licence takes one, and one more for each of its names until its sets are confirmed. "immune
/// globulin" (40 licences) fits; "human" (84) and "vaccine" (97) can't: for more licences than
/// this, each is not asked, and the reply says so.
const MOST_LICENCES: usize = 40;

/// The time one more listing can take: DailyMed's slowest answers in the run over 877 names took
/// about two seconds. With less left, the licences not yet asked are left out and the reply says so.
const ONE_LISTING: std::time::Duration = std::time::Duration::from_secs(3);

/// What is said of the sets offered, all of them or (`wide`) the first of more.
fn offer(sets: usize, wide: &str) -> String {
    if wide.is_empty() {
        choice(sets)
    } else {
        format!(
            "DailyMed's first {sets} matching label sets are offered; choose one by set ID.{wide}"
        )
    }
}

/// How many other sets an opened label names.
const OTHERS: usize = 10;

/// One page of DailyMed's listing, and its total when that is more than the page.
type Page = (Vec<CurrentLabel>, Option<usize>);

/// What the licences of a typed name give.
#[derive(Default)]
struct Licensed {
    /// The confirmed sets of the licences of which the name is a brand.
    own: Vec<CurrentLabel>,
    /// The other sets that belong: confirmed under a proper name, or another brand's of the
    /// asked brand's licence.
    belong: Vec<CurrentLabel>,
    /// The licences' sets in which DailyMed lists no product by a name of the licence.
    unconfirmed: Vec<CurrentLabel>,
    /// Every set found under a licence's number.
    numbers: Vec<DrugId>,
    /// What to say when not every licence was asked.
    wide: String,
    /// How many sets belong by a licence.
    confirmed: usize,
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

    /// A licence's sets, and those of them in which DailyMed lists a product by the typed name
    /// (`plain`, what its search by that name found, when it was asked) or by a name FDA gives the licence: one
    /// request with the number and the name, and none once every set is confirmed. One brand of a
    /// licence with several confirms by that brand alone, as a set can be another brand's.
    fn confirmed(
        &self,
        product: &CberProduct,
        (asked, plain): (&Text, Option<&[CurrentLabel]>),
    ) -> Result<(Vec<CurrentLabel>, Vec<DrugId>), Unread> {
        let bla = cber::application(product, &mut Vec::new()).ok_or_else(Unread::unlisted)?;
        let licensed = self.list(Filter::Application(&bla))?;
        let mut held: Vec<DrugId> = licensed
            .iter()
            .filter(|row| plain.is_some_and(|plain| listed(plain, row)))
            .map(|row| row.setid().clone())
            .collect();
        for name in product.label_names() {
            if held.len() == licensed.len() {
                break;
            }
            let name = Text::new(name).map_err(|_| Unread::unlisted())?;
            if plain.is_some() && name.as_str() == asked.as_str() {
                continue;
            }
            for row in self.list(Filter::Named(&bla, &name))? {
                if listed(&licensed, &row) && !held.contains(row.setid()) {
                    held.push(row.setid().clone());
                }
            }
        }
        Ok((licensed, held))
    }

    /// The sets of the licences that a typed name means, each asked in turn while the command has
    /// time for one more listing.
    fn licensed(
        &self,
        asked: &Text,
        names: &LabelNames,
        plain: Option<&[CurrentLabel]>,
    ) -> Result<Licensed, Unread> {
        let mut sets = Licensed::default();
        let worded: &[CberProduct] = if names.worded.len() > MOST_LICENCES {
            sets.wide = format!(
                " FDA's Purple Book has this name in the proper names of {} licences, more than are asked one by one, so not every label set is here; name the product.",
                names.worded.len()
            );
            &[]
        } else {
            &names.worded
        };
        let licences = names.own.iter().map(|product| (product, true));
        for (asked_of, (product, is_brand)) in licences
            .chain(worded.iter().map(|product| (product, false)))
            .enumerate()
        {
            if self.deadline.remaining() < ONE_LISTING {
                sets.wide = format!(
                    "{} DailyMed answered for {asked_of} of this name's {} licences in the time a command has, so not every label set is here; name the product.",
                    sets.wide,
                    names.own.len() + worded.len()
                );
                break;
            }
            let (licensed, held) = self.confirmed(product, (asked, plain))?;
            let other_brands = !held.is_empty()
                && is_brand
                && product.asked_brand().is_some()
                && product.several_brands();
            for row in licensed {
                sets.numbers.push(row.setid().clone());
                let to = if !held.contains(row.setid()) {
                    if other_brands {
                        &mut sets.belong
                    } else {
                        &mut sets.unconfirmed
                    }
                } else if is_brand {
                    &mut sets.own
                } else {
                    &mut sets.belong
                };
                add(to, row);
            }
        }
        sets.belong.retain(|row| !listed(&sets.own, row));
        sets.confirmed = sets.belong.len();
        Ok(sets)
    }

    /// Whether a whole name opens its one set: a brand's one confirmed set of its own licence,
    /// else the one set that belongs, unless a listing was cut short. `confirmed` counts the sets
    /// that belong by a licence.
    fn opens(
        &self,
        (asked, names): (&Text, &LabelNames),
        (own, belong): (&[CurrentLabel], &[CurrentLabel]),
        (confirmed, cut): (usize, bool),
    ) -> bool {
        if !names.own.is_empty() {
            return own.len() == 1;
        }
        let [only] = belong else { return false };
        if cut {
            false
        } else if confirmed == 1 {
            // A licence's one set: the typed name has to be its whole proper name.
            names.proper
        } else {
            // A name the Purple Book lacks: the whole name of a product in the one set.
            names.worded.is_empty() && self.is(only.setid(), asked)
        }
    }

    /// The sets of a typed name. One opens only for a whole name: a brand with one confirmed set
    /// of its own licence, a proper name or a product's name in DailyMed to which one set alone
    /// belongs. "None" is said only when the licences, the product names and the plain name search
    /// all have none.
    pub(super) fn of(&self, asked: &Text) -> Result<Found, Unread> {
        let names = cber::label_names(self.cx, asked);
        let (by_product, total) = self.page(Filter::Brand(asked))?;
        // A name of several licences is searched plainly once: what that finds is confirmed
        // without a request for each licence.
        let plain = if names.own.len() + names.worded.len() > 1 {
            Some(self.page(Filter::Name(asked))?)
        } else {
            None
        };
        let Licensed {
            mut own,
            mut belong,
            unconfirmed,
            numbers,
            mut wide,
            confirmed,
        } = self.licensed(
            asked,
            &names,
            plain.as_ref().map(|(rows, _)| rows.as_slice()),
        )?;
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
        let open = if !self.opens(
            (asked, &names),
            (&own, &belong),
            (confirmed, !wide.is_empty()),
        ) {
            None
        } else if names.own.is_empty() {
            belong.pop()
        } else {
            own.pop()
        };
        own.append(&mut belong);
        let mut found = Found {
            open,
            says: String::new(),
            rows: own,
            partial: !wide.is_empty(),
            product: match (names.own.as_slice(), names.worded.as_slice()) {
                ([only], _) | ([], [only]) => Some(only.clone()),
                _ => None,
            },
            numbered: false,
        };
        if found.open.is_some() {
            found.says = others(&found.rows, &wide);
        } else if !found.rows.is_empty() {
            found.says = offer(found.rows.len(), &wide);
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
            self.by_plain_name((asked, plain), &names, &wide, &mut found)?;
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
        (asked, plain): (&Text, Option<Page>),
        names: &LabelNames,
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
        let (mut rows, mut total) = match plain {
            Some(plain) => plain,
            None => self.page(Filter::Name(asked))?,
        };
        // One brand of several is not its licence's only name: the proper name is searched too.
        let mut names: Vec<&str> = Vec::new();
        for product in licences {
            names.extend(product.label_names());
            names.push(product.proper());
        }
        names.dedup();
        for name in names {
            if !rows.is_empty() {
                break;
            }
            let name = Text::new(name).map_err(|_| Unread::unlisted())?;
            if name.as_str() != asked.as_str() {
                (rows, total) = self.page(Filter::Name(&name))?;
            }
        }
        if rows.is_empty() {
            // The licences that weren't asked one by one can have sets.
            return if wide.is_empty() {
                Ok(())
            } else {
                Err(Unread::unlisted())
            };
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
        Ok(())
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
