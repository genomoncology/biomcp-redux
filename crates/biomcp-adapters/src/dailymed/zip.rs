//! Download and extract one historical DailyMed SPL XML document from its version zip archive.
use super::{
    LABEL_SPEC,
    spl::{MAX_BYTES, SplLabel},
    spl_parse,
};
use biodata::DrugId;
use biomcp_fetch::{Arg, Input, Leg, LocalDeadline, Read, RequestError};
use biomcp_types::{LabelVersionState as State, Reason};
use std::io::{Cursor, Read as IoRead};

/// Maximum compressed zip archive downloaded for one DailyMed SPL version.
const MAX_ZIP_BYTES: u64 = 25 * 1024 * 1024;
/// Maximum archive entries allowed before refusing a DailyMed zip.
const MAX_ENTRIES: usize = 256;
/// Maximum central-directory size allowed before refusing a DailyMed zip.
const MAX_DIRECTORY: usize = 256 * 1024;

const SPL_ZIP: biomcp_fetch::Endpoint = LABEL_SPEC
    .get("/dailymed/getFile.cfm")
    .accept("*/*")
    .bytes(MAX_ZIP_BYTES);

/// Fetch and parse one historical SPL version from DailyMed's zip endpoint, returning a typed
/// label-history state when the version cannot be downloaded, unpacked or decoded.
pub fn spl_version(leg: &Leg<'_>, set: &DrugId, version: u32) -> Result<SplLabel, State> {
    if !biomcp_types::DrugSource::OpenfdaLabel.accepts(set) {
        return Err(State::Damaged);
    }
    let set_text = set.to_string();
    let args = [
        ("setid", Arg::Text(&set_text)),
        ("type", Arg::Text("zip")),
        ("version", Arg::Num(u64::from(version))),
    ];
    let local_end = leg.local_deadline();
    let received = leg
        .call(&SPL_ZIP, Input::Params(&args), Read::bytes())
        .map_err(fetch_state)?;
    let xml = extract_xml(&received.value.0, &local_end)?;
    let doc = spl_parse::decode(&xml).map_err(|_| State::Damaged)?;
    doc.matches_version(set, version)
        .map_err(|_| State::Damaged)?;
    let record = doc.into_record().map_err(|_| State::Damaged)?;
    Ok(SplLabel {
        record,
        metadata: received.meta,
    })
}

fn fetch_state(error: RequestError) -> State {
    match error {
        RequestError::Source(source) if source.reason == Reason::TooLarge => State::TooLarge,
        _ => State::NotFetched,
    }
}

fn preflight_state(reason: Reason) -> State {
    match reason {
        Reason::TooLarge => State::TooLarge,
        Reason::Unsupported => State::Unsupported,
        Reason::DeadlineExceeded => State::NotFetched,
        _ => State::Damaged,
    }
}

fn check_deadline(end: &LocalDeadline) -> Result<(), State> {
    if end.expired() {
        Err(State::NotFetched)
    } else {
        Ok(())
    }
}

fn extract_xml(bytes: &[u8], end: &LocalDeadline) -> Result<String, State> {
    crate::sheet::check_zip(bytes, end, MAX_ENTRIES, MAX_DIRECTORY).map_err(preflight_state)?;
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|_| State::Damaged)?;
    let mut xml_index = None;
    for index in 0..archive.len() {
        check_deadline(end)?;
        let entry = archive.by_index(index).map_err(|_| State::Damaged)?;
        let name = entry.name().map_err(|_| State::Damaged)?;
        if !name.ends_with('/') && name.to_ascii_lowercase().ends_with(".xml") {
            if xml_index.is_some() {
                return Err(State::Damaged);
            }
            xml_index = Some(index);
        }
    }
    let index = xml_index.ok_or(State::Damaged)?;
    let mut entry = archive.by_index(index).map_err(|_| State::Damaged)?;
    let mut expanded = Vec::new();
    let mut chunk = [0u8; 8192];
    loop {
        check_deadline(end)?;
        let read = entry.read(&mut chunk).map_err(|_| State::Damaged)?;
        if read == 0 {
            break;
        }
        let next_len = expanded.len().checked_add(read).ok_or(State::TooLarge)?;
        if next_len as u64 > MAX_BYTES {
            return Err(State::TooLarge);
        }
        expanded.extend_from_slice(chunk.get(..read).ok_or(State::Damaged)?);
    }
    String::from_utf8(expanded).map_err(|_| State::Damaged)
}
