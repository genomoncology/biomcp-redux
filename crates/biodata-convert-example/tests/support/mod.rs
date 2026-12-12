//! Read a saved source reply the way a program that is not BioMCP would.
use serde_json::Value;
use std::path::Path;

pub(crate) type Failure = Box<dyn std::error::Error>;

/// The source's own reply body, unwrapped from BioMCP's recorded exchange. A large body is
/// recorded beside the exchange in a sidecar file the exchange names.
pub(crate) fn reply(path: &str) -> Result<Vec<u8>, Failure> {
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/replies")
        .join(path);
    let record: Value = serde_json::from_slice(&std::fs::read(&file)?)?;
    let sidecar = record.pointer("/exchanges/0/body/kind") == Some(&Value::from("sidecar"));
    Ok(match record.pointer("/exchanges/0/body/value") {
        Some(Value::String(name)) if sidecar => std::fs::read(file.with_file_name(name))?,
        Some(Value::String(text)) => text.clone().into_bytes(),
        Some(value) => serde_json::to_vec(value)?,
        None => return Err(format!("{path}: no recorded body").into()),
    })
}

pub(crate) fn record(value: impl serde::Serialize) -> Result<Value, Failure> {
    Ok(serde_json::to_value(value)?)
}
