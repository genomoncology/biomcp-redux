//! Which DailyMed label sets a typed name means, for `label` and `label-history` alike (1745).
//! DailyMed's own search comes first, and FDA's Purple Book adds the sets of the name's licences. A
//! label opens only when its document names the asked product, or carries the asked brand's own
//! licence number. Everything else is offered, and the reply says how each group was found.
use super::cber;
use crate::{Ctx, Outcome, next, status};
use biodata::{DrugId, DrugIdentityLevel, Text};
use biomcp_adapters::{
    dailymed::{self, CurrentLabel, Filter, SplProduct},
    purple_book::CberProduct,
};
use biomcp_fetch::{Deadline, RequestError, SourceSpec};
use biomcp_types::{
    DrugGet, DrugHeader, DrugPage, DrugSearch, DrugSource, Reason, ReplyBody, Request, Source,
    SourceOutcome, SourceStatus, StepKind,
};

/// A command has 20 seconds and DailyMed takes three requests a second, so 20 documents beside the
/// searches take about half of it. Of 1,070 names tried on January 2, 2027, 20 have more titles
/// than this, all everyday words such as milk, pollen and venom.
const MOST_DOCUMENTS: usize = 20;

/// How many other sets an opened label names.
const OTHERS: usize = 10;

/// What DailyMed has for a typed name.
pub(super) struct Found {
    /// The one label that is the asked product's own.
    pub(super) open: Option<CurrentLabel>,
    /// The sets to choose from, or the others beside the one opened.
    pub(super) rows: Vec<CurrentLabel>,
    /// What to say about `rows`; empty when there is nothing to add.
    pub(super) says: String,
    /// Whether the name is a product's own here or at the Purple Book. Otherwise DailyMed only matched
    /// it, as it finds a hand gel for adrenaline, and a name that another source gives goes first.
    pub(super) exact: bool,
    /// Whether sets can be missing or none of them names the product.
    pub(super) partial: bool,
    /// The CBER licences that the name names.
    pub(super) licences: Vec<CberProduct>,
    /// The one licence under which DailyMed lists every set here.
    pub(super) application: Option<DrugId>,
}

/// Whose request it is, until when, and for which source.
type Call<'a> = (&'a Ctx<'a>, Deadline<'a>, &'static SourceSpec);

/// Why DailyMed's answer is missing.
pub(super) struct Unread {
    pub(super) source: Box<SourceOutcome>,
    pub(super) local: Option<RequestError>,
}

impl Unread {
    /// DailyMed answered without what was needed from it.
    pub(super) fn unlisted() -> Self {
        let status = SourceStatus::Failed(Some(Reason::Unavailable));
        Self {
            source: Box::new(biomcp_adapters::registry::outcome(Source::Dailymed, status)),
            local: None,
        }
    }
}

/// The first page that a filter finds, and how many sets DailyMed counts. Each call has the
/// source's own time limit, as a name of 12 licences takes 13. A stale page can't show which sets
/// an openFDA label lacks.
fn page(
    (cx, deadline, spec): Call<'_>,
    filter: Filter<'_>,
) -> Result<(Vec<CurrentLabel>, usize), Unread> {
    let leg = cx.fetch.leg(spec, deadline).fresh(cx.fresh);
    let found = match dailymed::page(&leg, filter) {
        Ok(found) => found,
        Err(error) => {
            return Err(Unread {
                source: Box::new(status::source(Source::Dailymed, leg.finish(), Some(error))),
                local: status::local(error),
            });
        }
    };
    let stale = spec.source == Source::OpenfdaLabel && leg.take_report().stale;
    drop(leg.finish());
    if stale {
        Err(Unread::unlisted())
    } else {
        Ok(found)
    }
}

/// Every set that a filter finds. A cut page can't show which sets there are.
pub(super) fn list(call: Call<'_>, filter: Filter<'_>) -> Result<Vec<CurrentLabel>, Unread> {
    match page(call, filter)? {
        (rows, total) if rows.len() == total => Ok(rows),
        _ => Err(Unread::unlisted()),
    }
}

/// A name as DailyMed's search reads it where the typed form finds nothing: `Fluzone High-Dose`
/// finds none there, and `Fluzone High Dose` two.
fn unpunctuated(asked: &Text) -> Option<Text> {
    let plain: String = asked
        .as_str()
        .chars()
        .filter(|c| !matches!(c, '\'' | '’'))
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect();
    let plain = plain.split_whitespace().collect::<Vec<_>>().join(" ");
    Text::new(&plain).ok().filter(|plain| plain != asked)
}

/// What a title prints outside and inside its parentheses, before the labeler: the names of its
/// products, and their generic names.
fn title(row: &CurrentLabel) -> (String, String) {
    let title = row.title().as_str();
    let title = title.rsplit_once(" [").map_or(title, |(body, _)| body);
    let (mut products, mut generics, mut depth) = (String::new(), String::new(), 0usize);
    for c in title.chars() {
        depth += usize::from(c == '(');
        if depth == 0 {
            products.push(c);
        } else {
            generics.push(c);
        }
        if c == ')' {
            depth = depth.saturating_sub(1);
            products.push('|');
        }
    }
    (products, generics)
}

/// Whether a text holds the name as whole words, whatever stands between them.
fn holds(text: &str, key: &str) -> bool {
    let words: Vec<String> = text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(dailymed::name_key)
        .collect();
    (0..words.len()).any(|first| {
        let mut rest = key;
        for word in words.iter().skip(first) {
            match rest.strip_prefix(word.as_str()) {
                Some("") => return true,
                Some(left) => rest = left,
                None => return false,
            }
        }
        false
    })
}

fn listed(rows: &[CurrentLabel], row: &CurrentLabel) -> bool {
    rows.iter().any(|own| own.setid() == row.setid())
}

/// A set with the products of its document.
type Document<'a> = (&'a CurrentLabel, Vec<SplProduct>);

/// What DailyMed's search finds for a name, and in `cut` whether it finds more.
fn search(call: Call<'_>, asked: &Text, cut: &mut String) -> Result<Vec<CurrentLabel>, Unread> {
    let (mut searched, mut total) = page(call, Filter::Name(asked))?;
    if searched.is_empty()
        && let Some(plain) = unpunctuated(asked)
    {
        (searched, total) = page(call, Filter::Name(&plain))?;
    }
    if total > searched.len() {
        *cut = format!(
            " DailyMed finds {total} label sets by this name, more than the {} read; name the product.",
            searched.len()
        );
    }
    Ok(searched)
}

/// The licences' application numbers and the sets that DailyMed lists under them.
fn under_licences(
    call: Call<'_>,
    licences: &[CberProduct],
    cut: &mut String,
) -> Result<(Vec<DrugId>, Vec<CurrentLabel>), Unread> {
    let mut applications: Vec<DrugId> = Vec::new();
    let mut licensed: Vec<CurrentLabel> = Vec::new();
    for product in licences {
        let id = format!("BLA{}", product.number())
            .parse()
            .map_err(|_| Unread::unlisted())?;
        let (rows, total) = page(call, Filter::Application(&id))?;
        if total > rows.len() {
            *cut = format!(
                "{cut} DailyMed lists {total} label sets under licence {id}, more than the {} read.",
                rows.len()
            );
        }
        for row in rows {
            if !listed(&licensed, &row) {
                licensed.push(row);
            }
        }
        applications.push(id);
    }
    Ok((applications, licensed))
}

/// The sets whose documents can be read.
fn read<'a>((cx, deadline, _): Call<'_>, wanted: &[&'a CurrentLabel]) -> Vec<Document<'a>> {
    let mut documents: Vec<Document<'a>> = Vec::new();
    for row in wanted {
        let leg = cx
            .fetch
            .leg(&dailymed::LABEL_SPEC, deadline)
            .fresh(cx.fresh);
        let found = dailymed::products(&leg, row.setid());
        drop(leg.finish());
        if let Ok(Some(products)) = found {
            documents.push((*row, products));
        }
    }
    documents
}

/// The sets of a typed name, or `None` when neither DailyMed's search nor a licence has any.
pub(super) fn of(call: Call<'_>, asked: &Text) -> Result<Option<Found>, Unread> {
    let (licences, brand) = cber::licences(call.0, asked);
    let key = dailymed::name_key(asked.as_str());
    let mut cut = String::new();
    let searched = search(call, asked, &mut cut)?;
    let (applications, licensed) = under_licences(call, &licences, &mut cut)?;
    let added: Vec<&CurrentLabel> = licensed
        .iter()
        .filter(|row| !listed(&searched, row))
        .collect();
    let all = || searched.iter().chain(added.iter().copied());
    if all().next().is_none() {
        return Ok(None);
    }

    let (mut wanted, other): (Vec<_>, Vec<_>) = all().partition(|row| holds(&title(row).0, &key));
    if wanted.len() > MOST_DOCUMENTS {
        cut = format!(
            "{cut} {} titles hold this name, more than the {MOST_DOCUMENTS} label documents that are read for one name, so the sets are not sorted by whether a product is named exactly so.",
            wanted.len()
        );
        wanted.clear();
    } else if brand && wanted.len() + licensed.len() <= MOST_DOCUMENTS {
        wanted.extend(other.into_iter().filter(|row| listed(&licensed, row)));
    }
    let documents = read(call, &wanted);
    let unread = wanted.len() - documents.len();
    if unread > 0 {
        cut = format!("{cut} {unread} label documents could not be read, so no label was chosen.");
    }

    let own: Vec<&CurrentLabel> = documents
        .iter()
        .filter(|(_, products)| products.iter().any(|product| product.is_named(&key)))
        .map(|(row, _)| *row)
        .collect();
    let is_own = |row: &CurrentLabel| own.iter().any(|known| known.setid() == row.setid());
    // A generic name never opens, however few sets carry it.
    let generic = || {
        !licences.is_empty()
            || searched
                .iter()
                .any(|row| !is_own(row) && holds(&title(row).1, &key))
            || !documents
                .iter()
                .any(|(row, products)| is_own(row) && is_brand(products, &key))
    };
    let open = match own.as_slice() {
        _ if unread > 0 => None,
        [only] if brand || !generic() => Some(*only),
        _ if brand => by_licence(&documents, &key, &licences, &applications),
        _ => None,
    };

    let mut rows = own.clone();
    rows.extend(searched.iter().filter(|row| !is_own(row)));
    let found = rows.len() - own.len();
    rows.extend(added.iter().copied().filter(|row| !is_own(row)));
    let warned = rows.len() - own.len() - found;
    let says = match open {
        Some(open) => {
            // A brand's other labels are those under its licence.
            rows.retain(|row| {
                row.setid() != open.setid() && (!brand || is_own(row) || listed(&licensed, row))
            });
            others(&rows, &applications)
        }
        None => groups(asked, (own.len(), found, warned), &applications),
    };
    let application = match applications.as_slice() {
        [only] if open.iter().chain(&rows).all(|row| listed(&licensed, row)) => Some(only.clone()),
        _ => None,
    };
    Ok(Some(Found {
        partial: !cut.is_empty() || (open.is_none() && own.is_empty() && found == 0),
        exact: !licences.is_empty() || !own.is_empty(),
        says: format!("{says}{cut}").trim_start().to_owned(),
        open: open.cloned(),
        rows: rows.into_iter().cloned().collect(),
        licences,
        application,
    }))
}

/// Whether the name is a product's own in a document: FDA lists the product, and the name isn't its
/// generic name too.
fn is_brand(products: &[SplProduct], key: &str) -> bool {
    products
        .iter()
        .any(|product| product.is_named(key) && product.is_listed_by_fda())
        && !products.iter().any(|product| product.is_generic(key))
}

/// The one label under the licence number of a brand whose name several documents give, or none: a
/// document that names the brand, else a title that does, else any name FDA gives the licence.
fn by_licence<'a>(
    documents: &[Document<'a>],
    key: &str,
    licences: &[CberProduct],
    applications: &[DrugId],
) -> Option<&'a CurrentLabel> {
    let under = |product: &SplProduct| applications.iter().any(|id| product.is_under(id));
    let all_under = |products: &[SplProduct]| !products.is_empty() && products.iter().all(under);
    // One brand of a licence with several: a label that doesn't name it can be another brand's.
    let several = licences
        .iter()
        .any(|licence| licence.several_brands() && licence.asked_brand().is_some());
    let tests: [&dyn Fn(&Document<'a>) -> bool; 3] = [
        &|(_, products)| products.iter().any(|p| p.is_named(key) && under(p)),
        &|(row, products)| all_under(products) && holds(&title(row).0, key),
        &|(_, products)| {
            let named = |p| licences.iter().any(|licence| licence.is_named_as(p));
            !several && all_under(products) && products.iter().any(named)
        },
    ];
    let picked = tests
        .iter()
        .map(|test| documents.iter().filter(|own| test(own)).collect::<Vec<_>>())
        .find(|picked| !picked.is_empty())?;
    match picked.as_slice() {
        [(row, _)] => Some(row),
        _ => None,
    }
}

/// Say how the offered sets were found, in the order they stand in.
fn groups(
    asked: &Text,
    (own, found, warned): (usize, usize, usize),
    applications: &[DrugId],
) -> String {
    if found == 0 && warned == 0 {
        return choice(own);
    }
    let mut said = String::new();
    if own > 0 {
        said = format!(
            "DailyMed lists {own} {} with a product named {asked}. ",
            noun(own)
        );
    }
    if found > 0 {
        said = format!(
            "{said}DailyMed's search finds {found} {}{} by this name; it also matches ingredients and the beginnings of words, so a set can be another product's label. ",
            if own > 0 { "more " } else { "" },
            noun(found)
        );
    }
    if warned > 0 {
        let numbers: Vec<String> = applications.iter().map(ToString::to_string).collect();
        said = format!(
            "{said}DailyMed's label sets under licence {}{}: {warned}. No title names {asked}, so a set can be another product's label. ",
            numbers.join(" or "),
            if own + found > 0 {
                " that its search leaves out"
            } else {
                ""
            }
        );
    }
    format!("{said}Each is offered by its title; choose one by set ID.")
}

fn noun(sets: usize) -> &'static str {
    if sets == 1 { "label set" } else { "label sets" }
}

/// Say that the sets of an application or a name are to choose from.
pub(super) fn choice(sets: usize) -> String {
    format!(
        "DailyMed lists {sets} matching {}; choose one by set ID.",
        noun(sets)
    )
}

/// Name the other sets beside the one opened.
fn others(rows: &[&CurrentLabel], applications: &[DrugId]) -> String {
    if rows.is_empty() {
        return String::new();
    }
    let named: Vec<String> = rows
        .iter()
        .take(OTHERS)
        .map(|row| {
            let title = row.title().as_str();
            let name = title.split_once(" (").map_or(title, |(name, _)| name);
            format!("{} ({})", name.trim(), row.setid())
        })
        .collect();
    let more = match rows.len().saturating_sub(OTHERS) {
        0 => String::new(),
        more => format!(", and {more} more"),
    };
    let of = match applications {
        [only] => format!("under licence {only}"),
        _ => "found by this name".to_owned(),
    };
    format!(
        "DailyMed has other label sets {of}: {}{more}. Follow next to read them.",
        named.join("; ")
    )
}

/// Beside an opened label, offer the call that lists its licence's sets, or else the other sets.
pub(super) fn offer_others(cx: &Ctx<'_>, query: &DrugGet, found: &Found, out: &mut Outcome) {
    if found.rows.is_empty() {
        return;
    }
    let inputs: Vec<String> = match &found.application {
        Some(licence) => vec![licence.to_string()],
        None => found
            .rows
            .iter()
            .take(OTHERS)
            .map(|row| row.setid().to_string())
            .collect(),
    };
    for input in inputs {
        let get = Text::new(&input)
            .map_err(|_| biomcp_types::QueryInvalid::new(&["input"]))
            .and_then(|input| query.with_name(input));
        if let Some(get) = next::checked(get, Source::Dailymed, &mut out.problems) {
            step(cx, query, get, out);
        }
    }
}

fn step(cx: &Ctx<'_>, query: &DrugGet, get: DrugGet, out: &mut Outcome) {
    let source = match query.source() {
        DrugSource::OpenfdaLabel => Source::OpenfdaLabel,
        _ => Source::Dailymed,
    };
    let request = Request::GetDrug(get);
    out.next.push(next::Step::run(
        StepKind::Disambiguate,
        &[source],
        request,
        cx.fresh,
    ));
}

/// Offer the sets to choose from, each as the same read that was asked for. `guide` says on the
/// asked source what they are.
pub(super) fn offer(
    cx: &Ctx<'_>,
    query: &DrugGet,
    (rows, application): (&[CurrentLabel], Option<&DrugId>),
    (guide, partial): (&str, bool),
    base: &Outcome,
    read: impl Fn(&DrugId) -> Result<DrugGet, biomcp_types::QueryInvalid>,
) -> Outcome {
    let Ok(search) = DrugSearch::named(query.input().clone(), DrugSource::OpenfdaLabel, 50) else {
        return status::empty(biomcp_types::ReplyData::Usage(
            biomcp_types::UsageError::argument("input".into()),
        ));
    };
    let mut out = status::empty(DrugPage::into_reply(search.clone(), None));
    out.problems.extend(base.problems.iter().cloned());
    let asked = query.source().source();
    out.sources.extend(
        base.sources
            .iter()
            .filter(|row| row.source == asked)
            .cloned(),
    );
    if out.sources.is_empty() {
        out.sources
            .push(biomcp_adapters::registry::outcome(asked, SourceStatus::Ok));
    }
    if let Some(source) = out.sources.first_mut() {
        source.guide(guide);
    }
    let mut dailymed = biomcp_adapters::registry::outcome(Source::Dailymed, SourceStatus::Ok);
    dailymed.count = Some(rows.len() as u64);
    dailymed.retrieved_count = Some(rows.len() as u32);
    out.sources.push(dailymed);
    let application = application_text(application, &mut out.problems);
    let mut items = Vec::with_capacity(rows.len());
    for row in rows {
        items.push(header(row, application.as_ref(), None, &mut out.problems));
        if let Some(get) = next::checked(read(row.setid()), Source::Dailymed, &mut out.problems) {
            step(cx, query, get, &mut out);
        }
    }
    let total = items.len() as u64;
    out.page = Some(status::page_info(0, items.len() as u32, total));
    out.body = (DrugPage {
        items: items.into(),
        total: Some(total),
        application_type_matched: None,
        application_type_not_stated: None,
    })
    .with_query(search);
    status::item(&mut out, true, false, partial);
    out
}

pub(super) fn application_text(
    application: Option<&DrugId>,
    problems: &mut Vec<biomcp_types::Problem>,
) -> Option<Text> {
    next::checked(
        Text::new(&application?.to_string()),
        Source::Dailymed,
        problems,
    )
}

/// A set as DailyMed lists it, by the name its title starts with unless `name` is given.
pub(super) fn header(
    row: &CurrentLabel,
    application: Option<&Text>,
    name: Option<Text>,
    problems: &mut Vec<biomcp_types::Problem>,
) -> DrugHeader {
    let mut header = DrugHeader::new(
        DrugSource::OpenfdaLabel,
        row.setid().clone(),
        DrugIdentityLevel::SplSet,
    );
    header.name = name.or_else(|| {
        row.title()
            .as_str()
            .split_once(" (")
            .and_then(|(brand, _)| {
                next::checked(Text::new(brand.trim()), Source::Dailymed, problems)
            })
            .or_else(|| Some(row.title().clone()))
    });
    header.version = next::checked(
        Text::new(&row.spl_version().to_string()),
        Source::Dailymed,
        problems,
    );
    header.effective_date = row.published_date().map(Into::into);
    header.application_numbers = application.cloned().into_iter().collect::<Vec<_>>().into();
    let url = format!(
        "https://dailymed.nlm.nih.gov/dailymed/drugInfo.cfm?setid={}",
        row.setid()
    );
    header.url = next::checked(Text::new(&url), Source::Dailymed, problems);
    header
}
