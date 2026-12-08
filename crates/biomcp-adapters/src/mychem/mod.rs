//! Canonical MYCHEM source declaration.
use biomcp_fetch::Read;
use biomcp_fetch::{KeyUse, SourceSpec, Terms};
use biomcp_types::Source;
use std::time::Duration;
/// Publisher policy shared by health, request admission and response outcomes.
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    source: Source::Mychem,
    base: "https://mychem.info/v1",
    terms: Terms {
        name: crate::drug_sources::MYCHEM_TERMS.name,
        url: crate::drug_sources::MYCHEM_TERMS.url,
        usage: crate::drug_sources::MYCHEM_TERMS.usage,
    },
    quota: &crate::quotas::BIOTHINGS,
    key: KeyUse::None,
    deadline: Duration::from_secs(15),
    command_budget: None,
};
mod chembl_names;
mod links;
mod map;
mod name_hits;
mod names;
mod normalize;
mod raw;
use biomcp_fetch::{Arg, Endpoint, Freshness, Leg, PathSegment, RequestError};
use biomcp_types::{DrugCard, DrugPage};
pub use chembl_names::{ChemblNames, ChemblRecord, chembl_names};
pub use name_hits::{NameHit, NameHits, search_names};
/// Reviewed identity fields, excluding every unapproved source component.
pub const SEARCH_FIELDS: &str = "drugbank.id,drugbank.name,chembl.molecule_chembl_id,chembl.pref_name,chembl.molecule_type,\
                    gtopdb.ligand_id,gtopdb.name,gtopdb.type,unii.unii,unii.display_name,unii.ingredient_type,ndc.product_id,\
                    ndc.productndc,ndc.producttypename,ndc.nonproprietaryname,ndc.proprietaryname";
const CARD_FIELDS: &str = concat!(
    "drugbank.id,drugbank.name,chembl.molecule_chembl_id,chembl.pref_name,chembl.molecule_type,gtopdb.ligand_id,gtopdb.name,\
                    gtopdb.type,unii.unii,unii.display_name,unii.ingredient_type,ndc.product_id,ndc.productndc,ndc.producttypename,\
                    ndc.nonproprietaryname,ndc.proprietaryname",
    ",drugbank.synonyms,chembl.atc_classifications,chembl.molecule_hierarchy,chembl.molecule_synonyms,drugcentral.id,drugcentral.synonyms,drugcentral.xrefs,\
                    gtopdb.synonyms,gtopdb.chembl_id,gtopdb.xrefs,unii.rxcui,unii.ncit,ndc.applicationnumber,ndc.dosageformname,\
                    ndc.package,openfda.generic_name,openfda.brand_name,openfda.spl_set_id,openfda.application_number"
);
/// The fields a name lookup reads: names, synonyms and types, without the card's packages and
/// cross-references, which for a drug sold in thousands of products overflow the reply limit.
const NAME_READ_FIELDS: &str = "drugbank.name,drugbank.synonyms,chembl.pref_name,chembl.molecule_type,\
                    chembl.molecule_synonyms,drugcentral.synonyms,gtopdb.name,gtopdb.type,gtopdb.synonyms,\
                    unii.display_name,unii.ingredient_type,ndc.producttypename,ndc.nonproprietaryname,\
                    ndc.proprietaryname,openfda.generic_name,openfda.brand_name";
/// Synonym fields the source's free-text search does not reach, such as a development code.
const NAME_FIELDS: &str = "drugbank.synonyms,gtopdb.synonyms,drugcentral.synonyms,\
                    chembl.molecule_synonyms.molecule_synonym";
const SEARCH: Endpoint = SPEC.get("/query").fresh(Freshness::Days(7));
const GET: Endpoint = SPEC.get("/chem").fresh(Freshness::Days(7));
/// Fetch one literal native page with policy applied before cache and transport identity.
pub fn search(
    leg: &Leg<'_>,
    query: &str,
    limit: u32,
    offset: u32,
) -> Result<(crate::Mapped<DrugPage>, u32), RequestError> {
    search_fields(leg, query, limit, offset, SEARCH_FIELDS, names::matching)
}
/// Number of native rows considered for promotion on default discovery.
pub const RANKED_ROWS: u32 = 250;
const RANK_FIELDS: &str = "drugbank.synonyms,chembl.molecule_synonyms.molecule_synonym,drugcentral.synonyms,\
                    gtopdb.synonyms,openfda.generic_name,openfda.brand_name";
/// Rank one fixed prefix before applying user offsets. Later rows retain the source order.
/// Return consumed page slots and whether the native read was short.
pub fn search_ranked(
    leg: &Leg<'_>,
    query: &str,
    limit: u32,
    offset: u32,
) -> Result<(crate::Mapped<DrugPage>, u32, bool), RequestError> {
    let fields = format!("{SEARCH_FIELDS},{RANK_FIELDS}");
    if offset >= RANKED_ROWS {
        let (mapped, received) =
            search_fields(leg, query, limit, offset, &fields, names::exact_matching)?;
        let short = crate::native_page_short(offset, limit, mapped.value.total, received);
        return Ok((mapped, received, short));
    }
    let (mut mapped, received) =
        search_fields(leg, query, RANKED_ROWS, 0, &fields, names::exact_matching)?;
    mapped
        .value
        .items
        .sort_by_key(|row| row.matched_name.is_none());
    // A rejected native row still consumes a position. Never assign its slot to a tail row.
    let consumed = received.saturating_sub(offset).min(limit);
    mapped.value.items = mapped
        .value
        .items
        .into_vec()
        .into_iter()
        .skip(offset as usize)
        .take(consumed as usize)
        .collect();
    let short = crate::native_page_short(0, RANKED_ROWS, mapped.value.total, received);
    Ok((mapped, consumed, short))
}
/// One source row stating a name, with the structure that row describes.
#[derive(Debug)]
pub struct NameRecord {
    /// Native row identifier.
    pub id: String,
    /// Structure identity; product rows have none and never count as another drug.
    pub structure: Option<String>,
    /// The drug's names, one per value; product names only for a row with no others.
    pub names: Vec<biodata::Text>,
    /// The main name each of the row's sources gives it, not its synonyms or products.
    pub preferred: Vec<String>,
    /// The synonyms the source types as official, which a name cap always keeps.
    pub official: Vec<String>,
}
/// A bounded native candidate window, before and after identity admission.
#[derive(Debug)]
pub struct NamePage {
    /// Native matching count, including candidates outside this window.
    pub total: u64,
    /// Native rows consumed before refusal or exact-name filtering.
    pub received: u32,
    /// Admitted rows stating the requested name.
    pub records: Vec<NameRecord>,
}
/// Read the first rows stating one name, across free text and the synonym fields.
pub fn name_records(
    leg: &Leg<'_>,
    query: &str,
    limit: u32,
) -> Result<crate::Mapped<NamePage>, RequestError> {
    let phrase = format!("\"{}\"", query.replace('\\', "\\\\").replace('"', "\\\""));
    let scoped = crate::drug_sources::components::allowed_fields(leg, NAME_FIELDS);
    let q = std::iter::once(phrase.clone())
        .chain(
            scoped
                .split(',')
                .filter(|field| !field.is_empty())
                .map(|field| format!("{field}:{phrase}")),
        )
        .collect::<Vec<_>>()
        .join(" OR ");
    let fields = crate::drug_sources::components::allowed_fields(leg, NAME_READ_FIELDS);
    let reply = leg
        .call(
            &SEARCH,
            biomcp_fetch::Input::Params(&[
                ("q", Arg::Text(&q)),
                ("size", Arg::Num(limit as u64)),
                ("fields", Arg::Text(&fields)),
            ]),
            Read::<raw::Page>::json()
                .check(&|_| Ok(()))
                .cache_if(&raw::Page::identities_admitted),
        )?
        .value;
    let total = reply.total;
    let received = reply.hits.len() as u32;
    let mapped = names::name_records(reply, leg, query)
        .map_err(|_| biomcp_fetch::bad_reply(Source::Mychem, None))?;
    Ok(crate::Mapped {
        refusals: mapped.refusals,
        value: NamePage {
            total,
            received,
            records: mapped.value,
        },
        problems: mapped.problems,
    })
}
fn search_fields(
    leg: &Leg<'_>,
    query: &str,
    limit: u32,
    offset: u32,
    requested: &str,
    matching: names::NameMatch,
) -> Result<(crate::Mapped<DrugPage>, u32), RequestError> {
    let reply = search_reply(leg, query, limit, offset, requested)?;
    let received = reply.hits.len() as u32;
    map::page(reply, leg, query, matching, |_, _, _, _| {})
        .map(|page| (page, received))
        .map_err(|_| biomcp_fetch::bad_reply(Source::Mychem, None))
}
fn search_reply(
    leg: &Leg<'_>,
    query: &str,
    limit: u32,
    offset: u32,
    requested: &str,
) -> Result<raw::Page, RequestError> {
    let fields = crate::drug_sources::components::allowed_fields(leg, requested);
    Ok(leg
        .call(
            &SEARCH,
            biomcp_fetch::Input::Params(&[
                ("q", Arg::Text(query)),
                ("size", Arg::Num(limit as u64)),
                ("from", Arg::Num(offset as u64)),
                ("fields", Arg::Text(&fields)),
            ]),
            Read::<raw::Page>::json()
                .check(&|_| Ok(()))
                .cache_if(&raw::Page::identities_admitted),
        )?
        .value)
}
/// Explain why a DrugBank identifier cannot select a BioMCP MyChem record.
pub fn get_scope(input: &str) -> Option<&'static str> {
    let (prefix, digits) = input.split_at_checked(2)?;
    (prefix.eq_ignore_ascii_case("DB")
        && digits.len() == 5
        && digits.bytes().all(|b| b.is_ascii_digit()))
    .then_some("MyChem.info drug gets accept a drug name or a native MyChem record ID. BioMCP has no DrugBank-ID lookup route.")
}

/// Retrieve an exact native document and verify the returned identity, never searching by name.
pub fn get(leg: &Leg<'_>, id: &str) -> Result<crate::Mapped<DrugDocument>, RequestError> {
    let segment = PathSegment::new(id).map_err(RequestError::Input)?;
    let fields = crate::drug_sources::components::allowed_fields(leg, CARD_FIELDS);
    let (reply, received) = if id.bytes().all(|b| b.is_ascii_digit()) {
        get_by_key(leg, id, &fields)?
    } else {
        leg.call(
            &GET.clone().with_segments(&[segment]),
            biomcp_fetch::Input::Params(&[("fields", Arg::Text(&fields))]),
            Read::<raw::Hit>::json().check(&|hit| {
                if hit.id == id || hit.states_chembl_id(id) {
                    Ok(())
                } else {
                    Err(biomcp_decode::BadReply)
                }
            }),
        )
        .map(|received| (received.value, received.meta))?
    };
    let mut card =
        map::card(reply, leg).map_err(|_| biomcp_fetch::bad_reply(Source::Mychem, None))?;
    card.value.card.retrieved = crate::drug_sources::received_date(received.fetched);
    Ok(card)
}

/// Read the record stored under an all-digit key. MyChem's record endpoint reads such an ID as
/// a PubChem compound number and serves that compound, not the record a search lists under the
/// key, such as an antibody's GtoPdb record keyed by its PubChem substance number. Only the
/// query endpoint reads the key itself.
fn get_by_key(
    leg: &Leg<'_>,
    id: &str,
    fields: &str,
) -> Result<(raw::Hit, biomcp_fetch::ReplyMetadata), RequestError> {
    let q = format!("_id:\"{id}\"");
    let received = leg.call(
        &SEARCH,
        biomcp_fetch::Input::Params(&[
            ("q", Arg::Text(&q)),
            ("size", Arg::Num(1)),
            ("fields", Arg::Text(fields)),
        ]),
        Read::<raw::Page>::json().check(&|page| {
            let keyed = |hit: &crate::raw::Field<raw::Hit>| {
                hit.as_ref().is_some_and(|hit| hit.id == id)
            };
            if page.hits.len() <= 1 && page.hits.iter().all(keyed) {
                Ok(())
            } else {
                Err(biomcp_decode::BadReply)
            }
        }),
    )?;
    let hit = received.value.hits.into_iter().next();
    let hit = hit.and_then(crate::raw::Field::value).ok_or_else(|| {
        RequestError::from(biomcp_fetch::SourceError {
            source: Source::Mychem,
            reason: biomcp_types::Reason::NotFound,
            status: Some(200),
            tls_cause: None,
            retry_after: None,
        })
    })?;
    Ok((hit, received.meta))
}

/// One exact native document, separating its small identity from complete native links.
#[derive(Debug)]
pub struct DrugDocument {
    /// Identity and native aliases, with no implicit product selection.
    pub card: DrugCard,
    /// All checked native cross-references, products and hierarchy links in stable order.
    pub xrefs: Box<[biodata::DrugIdentityRelation]>,
}

/// Publisher components named by the request projection, before disabled fields are removed.
pub fn requested_components(
    search: bool,
    ranked: bool,
) -> impl Iterator<Item = &'static crate::registry::Component> {
    let fields = if search { SEARCH_FIELDS } else { CARD_FIELDS };
    let extra = if ranked { RANK_FIELDS } else { "" };
    crate::drug_sources::components::all().filter(move |component| {
        fields
            .split(',')
            .chain(extra.split(','))
            .any(|field| field.split('.').next() == Some(component.name))
    })
}

/// Complete source policy and command declaration.
pub(crate) mod decl;
