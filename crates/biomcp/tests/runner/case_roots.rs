//! Replay-only cases reuse an idle environment root, one case at a time, instead of each case
//! making and deleting its own (1480). Each case still gets its own case cache: replay writes
//! every reply there and later steps read it back, so sharing one would let a case see another's
//! writes. A root goes back for reuse only when it holds exactly what a fresh root and the case's
//! configuration hold.
use super::{case_data::Case, launch::CASE_CACHE};
use std::{
    collections::BTreeSet,
    ffi::OsString,
    fs, io,
    path::Path,
    sync::{Arc, MutexGuard, PoisonError},
};

/// Idle roots during a case run; `None` outside one, so every case then gets a fresh root.
#[expect(
    clippy::disallowed_types,
    reason = "Trial workers lease and return replay roots one case at a time"
)]
static IDLE: std::sync::Mutex<Option<Vec<tempfile::TempDir>>> = std::sync::Mutex::new(None);

fn idle() -> MutexGuard<'static, Option<Vec<tempfile::TempDir>>> {
    IDLE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Run the selected trials with reuse on, then delete every idle root.
pub(super) fn scope<T>(run: impl FnOnce() -> T) -> T {
    *idle() = Some(Vec::new());
    let result = run();
    drop(idle().take());
    result
}

/// A case whose every step replays saved replies keeps no state outside its case cache. Cases
/// that read the cache offline, set its acquisition time or start a server keep a private root.
pub(super) fn reusable(case: &Case) -> bool {
    case.replay.is_some()
        && case.cache_acquired.is_none()
        && case
            .steps
            .iter()
            .all(|step| !step.offline && !step.hosted && !step.http)
}

/// An idle root for a reusable case when reuse is on and one is free, otherwise a fresh one.
pub(super) fn lease(reusable: bool) -> io::Result<Arc<tempfile::TempDir>> {
    let reused = reusable
        .then(|| idle().as_mut().and_then(Vec::pop))
        .flatten();
    match reused {
        Some(root) => Ok(Arc::new(root)),
        None => biomcp_test_support::environment::new().map(Arc::new),
    }
}

/// Offer a passed case's root for reuse. Its case cache is deleted first; a root still shared,
/// or holding anything a fresh root and the case's configuration would not, is deleted instead.
pub(super) fn release(root: Arc<tempfile::TempDir>) {
    let Ok(root) = Arc::try_unwrap(root) else {
        return;
    };
    if clean(root.path()).unwrap_or(false)
        && let Some(idle) = idle().as_mut()
    {
        idle.push(root);
    }
}

fn clean(root: &Path) -> io::Result<bool> {
    match fs::remove_dir_all(root.join(CASE_CACHE)) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
        _ => {}
    }
    let config = root.join("config/biomcp");
    Ok(holds(root, &["cache", "config", "home"])?
        && holds(&root.join("home"), &[])?
        && holds(&root.join("cache"), &[])?
        && holds(&root.join("config"), &["biomcp"])?
        && holds(&config, &["config.json"])?
        && fs::symlink_metadata(config.join("config.json"))?.is_file())
}

/// Whether a real directory, not a link, holds exactly these names.
fn holds(directory: &Path, names: &[&str]) -> io::Result<bool> {
    if !fs::symlink_metadata(directory)?.is_dir() {
        return Ok(false);
    }
    let found = fs::read_dir(directory)?
        .map(|entry| entry.map(|entry| entry.file_name()))
        .collect::<io::Result<BTreeSet<_>>>()?;
    Ok(found == names.iter().map(OsString::from).collect())
}
