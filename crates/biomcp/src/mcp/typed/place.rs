//! Only the registry can say whether a state name also names a city.
use super::reading::{Alternative, Fields, Placed, Reading, Several};
use super::{Catalog, catalog::front_map::ENTITY_TOOLS, choice, spelled};
use crate::command::{Context, Outcome};
use serde_json::{Value, json};
use std::{ffi::OsString, io};

type Answer = (Vec<OsString>, Outcome, Value);

pub(in crate::mcp) fn trial_place(
    catalog: &Catalog,
    context: Context<'_>,
    http: bool,
    args: &[OsString],
) -> io::Result<Option<Answer>> {
    let (Some(read), Some(tool)) = (&catalog.reading, &catalog.current) else {
        return Ok(None);
    };
    let Some(place) = &read.place else {
        return Ok(None);
    };
    let Some((_, _, placed, ..)) = ENTITY_TOOLS.iter().find(|(name, ..)| *name == tool) else {
        return Ok(None);
    };
    let run = if http {
        crate::command::tool_http
    } else {
        crate::command::tool
    };
    let words =
        |fields: &Fields| spelled(context.root, placed, fields, context.globals.fresh)?.ok();
    let mut args = args.to_vec();
    let mut selected = read.clone();
    let mut choices = Vec::new();
    let mut notice = None;
    let first_page = read
        .fields
        .get(read.action)
        .and_then(|v| v.get("next_page"))
        .is_none();
    if let Some(Alternative::State { city, filter }) = &place.alternative {
        let lookup = city_lookup(city, context.globals.fresh);
        let found = run(&lookup, context)?;
        let state = with_filter(read, filter, false);
        match total(&found)? {
            Some(0) => {
                let Some(state_args) = words(&state.fields) else {
                    return Ok(None);
                };
                args = state_args;
                selected = state;
            }
            _ if !first_page => {}
            n => {
                notice = Some(state_notice(city, filter, n.is_some()));
                for fields in [&read.fields, &state.fields] {
                    if let Some(step) = choice(context, placed, fields, http) {
                        choices.push(serde_json::to_value(step)?);
                    }
                }
            }
        }
    }
    let mut answer = run(&args, context)?;
    if total(&answer)? == Some(0) {
        if first_page {
            match &place.alternative {
                Some(Alternative::Conflict(several)) => {
                    let usage = conflict(context, placed, several, http)?;
                    return Ok(Some((args, usage, read.call(tool))));
                }
                Some(Alternative::City { message, filter }) => {
                    let city = with_filter(read, filter, true);
                    notice = Some(message.clone());
                    if let Some(step) = choice(context, placed, &city.fields, http) {
                        choices.push(serde_json::to_value(step)?);
                    }
                }
                _ => {}
            }
        }
        let broad = with_filter(read, &place.without, true);
        let count = match words(&broad.fields) {
            Some(args) => total(&run(&args, context)?)?,
            None => None,
        };
        explain_empty(answer.value_mut()?, count);
    }
    offer(&mut answer, notice, choices)?;
    Ok(Some((args, answer, selected.call(tool))))
}

fn state_notice(city: &str, filter: &str, known: bool) -> String {
    if known {
        format!(
            "{city} names both a city and a US state. Showing city matches. The state search uses {filter}."
        )
    } else {
        format!(
            "ClinicalTrials.gov could not confirm whether {city} is a city. The state search uses {filter}."
        )
    }
}

fn conflict(
    context: Context<'_>,
    placed: &Placed,
    several: &Several,
    http: bool,
) -> io::Result<Outcome> {
    let next = super::offered(context, placed, several, http);
    let refused = super::rejected(&several.argument, &several.valid, next, None, several.cause);
    crate::command::usage_envelope(refused.error, crate::command::Encoding::Mcp)
}

fn offer(answer: &mut Outcome, notice: Option<String>, choices: Vec<Value>) -> io::Result<()> {
    if let Some(message) = notice
        && matches!(answer.status, crate::exit::Status::Success)
    {
        let reply = answer.value_mut()?;
        explain(reply, message);
        if let Some(next) = array(reply, "next") {
            next.splice(..0, choices);
        }
    }
    Ok(())
}

/// A projected place choice comes back as a regular typed registry query, without a reading.
pub(super) fn empty_choice(reply: &mut Value) {
    if reply.get("status").and_then(Value::as_str) != Some("complete")
        || reply.pointer("/page/total").and_then(Value::as_u64) != Some(0)
    {
        return;
    }
    let Some(query) = reply.pointer("/query/query").and_then(Value::as_str) else {
        return;
    };
    let site = query
        .strip_prefix("AREA[OverallStatus](")
        .and_then(|rest| rest.split_once(") AND "))
        .map_or(query, |(_, site)| site);
    if site.starts_with("SEARCH[Location](AREA[LocationCity]")
        || site.starts_with("SEARCH[Location](AREA[LocationState]")
    {
        explain(
            reply,
            format!("ClinicalTrials.gov found no matching trials for the site filter {site}."),
        );
    }
}

/// Check for the city across all conditions, independently of the requested trial filters.
fn city_lookup(city: &str, fresh: bool) -> Vec<OsString> {
    let filter = biomcp_types::registry_filter(&[], &[("LocationCity", vec![city.to_owned()])]);
    let mut lookup = ["search", "trial", &filter, "--limit", "1"]
        .map(OsString::from)
        .to_vec();
    if fresh {
        lookup.insert(2, "--fresh".into());
    }
    lookup
}

/// Retain the caller's other options, including multiple statuses in the registry filter.
fn with_filter(read: &Reading, filter: &str, remove_country: bool) -> Reading {
    let mut changed = read.clone();
    if let Some(options) = changed
        .fields
        .get_mut(read.action)
        .and_then(Value::as_object_mut)
    {
        if remove_country {
            options.shift_remove("country");
        }
        if filter.is_empty() {
            options.shift_remove("query");
        } else {
            options.insert("query".into(), json!(filter));
        }
    }
    changed
}

fn explain_empty(reply: &mut Value, count: Option<u64>) {
    let message = match count {
        Some(0) => return,
        Some(1) => "ClinicalTrials.gov found 1 trial without the place filter.".into(),
        Some(n) => format!("ClinicalTrials.gov found {n} trials without the place filter."),
        None => "ClinicalTrials.gov could not check the search without the place filter.".into(),
    };
    explain(reply, message);
}

fn total(answer: &Outcome) -> io::Result<Option<u64>> {
    let reply = answer.value()?;
    if reply.get("status").and_then(Value::as_str) != Some("complete") {
        return Ok(None);
    }
    Ok(reply.pointer("/page/total").and_then(Value::as_u64))
}

fn array<'a>(value: &'a mut Value, key: &str) -> Option<&'a mut Vec<Value>> {
    value
        .as_object_mut()?
        .entry(key)
        .or_insert_with(|| json!([]))
        .as_array_mut()
}

fn explain(reply: &mut Value, message: String) {
    let Some(rows) = reply.get_mut("sources").and_then(Value::as_array_mut) else {
        return;
    };
    let Some((index, source)) = rows
        .iter_mut()
        .enumerate()
        .find(|(_, row)| row.get("source").and_then(Value::as_str) == Some("ctgov"))
    else {
        return;
    };
    let Some(notices) = array(source, "notices") else {
        return;
    };
    let at = format!("/sources/{index}/notices/{}", notices.len());
    notices.push(json!({"kind":"request-guidance", "message":message}));
    if let Some(status) = reply.get_mut("status") {
        *status = json!("partial");
    }
    if let Some(rows) = array(reply, "incomplete") {
        rows.push(json!({"at":at,"source":"ctgov"}));
    }
}
