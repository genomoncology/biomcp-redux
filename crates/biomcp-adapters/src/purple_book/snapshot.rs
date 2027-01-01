//! The newest Purple Book list BioMCP holds: a manual import or the shipped one.
use super::decode::{FULL_ROSTER_SUFFIX, Release, ReleaseMonth, decode};
use super::read::{NAME, PATH, SPEC};
use super::stored::Stored;
use biomcp_fetch::{Bundle, CacheError, Find, Freshness, KeyKind, Leg, RequestError, RowFormat};
use biomcp_types::CopyReceipt;
use std::marker::PhantomData;

pub(super) const MAX_FILE_BYTES: u64 = 4 * 1024 * 1024;
pub(super) const BUNDLE: Bundle<Stored> = Bundle {
    spec: &SPEC,
    name: NAME,
    path: PATH,
    format: RowFormat::NativeCsv {
        max_bytes: MAX_FILE_BYTES,
    },
    fresh: Freshness::Days(31),
    row: PhantomData,
};

pub(super) fn seed() -> Result<Release, RequestError> {
    decode(include_bytes!("seed.csv")).map_err(|_| biomcp_fetch::bad_reply(SPEC.source, None))
}

pub(super) struct Selected {
    pub(super) rows: Vec<Stored>,
    pub(super) month: ReleaseMonth,
    pub(super) full_roster: bool,
    copy: CopyReceipt,
}

/// The release month names the copy, as FDA dates its list to a month.
fn revision(month: &ReleaseMonth) -> Result<Option<biodata::Text>, RequestError> {
    biodata::Text::new(&month.label())
        .map(Some)
        .map_err(|_| biomcp_fetch::bad_reply(SPEC.source, None))
}

fn bundled(seed: Release) -> Result<Selected, RequestError> {
    Ok(Selected {
        rows: seed.rows,
        copy: CopyReceipt {
            revision: revision(&seed.month)?,
            ..CopyReceipt::bundled(None)
        },
        month: seed.month,
        full_roster: true,
    })
}

/// Every row of the newest list, whatever keys the version that imported it stored.
pub(super) fn snapshot(leg: &Leg<'_>) -> Result<Selected, RequestError> {
    let stored = leg.manual_rows(&BUNDLE, Find::PrefixOrUnindexed(KeyKind::Alias, ""))?;
    let seed = seed()?;
    if let Some((rows, info)) = stored {
        let date = info.data_date.as_deref().ok_or(CacheError::Encoding)?;
        let full_date = date.strip_suffix(FULL_ROSTER_SUFFIX);
        let month =
            ReleaseMonth::from_key(full_date.unwrap_or(date)).map_err(|_| CacheError::Encoding)?;
        if month > seed.month {
            return Ok(Selected {
                rows,
                copy: CopyReceipt::cached(info.retrieved_at, revision(&month)?),
                month,
                full_roster: full_date.is_some(),
            });
        }
    }
    bundled(seed)
}

/// The rows of the newest list and the copy they come from.
pub(super) fn roster(leg: &Leg<'_>) -> Result<(Vec<Stored>, CopyReceipt), RequestError> {
    snapshot(leg).map(|list| (list.rows, list.copy))
}

/// The newest readable list that names each product's FDA center. A list imported by an older
/// version names none, so the shipped list answers for it.
pub(super) fn centers(leg: &Leg<'_>) -> Result<(Vec<Stored>, CopyReceipt), RequestError> {
    match roster(leg) {
        Ok(list) if list.0.iter().any(|row| row.center.is_some()) => Ok(list),
        _ => seed().and_then(bundled).map(|list| (list.rows, list.copy)),
    }
}
