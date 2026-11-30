//! Hosted refreshes use server policy, store and quota state without a caller context.
use biomcp_fetch::{Cancellation, Fetch, RequestError};
use serde_json::json;
use std::{
    io::{self, Write},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

pub(crate) struct Refresh {
    cancel: Cancellation,
    worker: Option<JoinHandle<()>>,
}

impl Refresh {
    pub(crate) fn start(
        fetch: &Fetch,
        interval: Option<Duration>,
        max_use: super::DeclaredUse,
    ) -> io::Result<Self> {
        let fetch = fetch.restrict_sources(super::hosted_use::disabled(Some(max_use), None));
        let (fetch, cancel) = fetch.cancellable().map_err(io::Error::other)?;
        let stop = cancel.clone();
        let worker = thread::Builder::new()
            .name("hosted-bundle-refresh".into())
            .spawn(move || run(&fetch, &stop, interval))?;
        Ok(Self {
            cancel,
            worker: Some(worker),
        })
    }
}

impl Drop for Refresh {
    fn drop(&mut self) {
        self.cancel.cancel();
        if let Some(worker) = self.worker.take() {
            worker.thread().unpark();
            if worker.join().is_err() {
                log(
                    json!({"event":"hosted_bundle_refresh","outcome":"failed","reason":"worker-stopped"}),
                );
            }
        }
    }
}

fn run(fetch: &Fetch, stop: &Cancellation, interval: Option<Duration>) {
    let mut schedule: Vec<_> = biomcp_query::sources::hosted_bundles()
        .filter(|bundle| !fetch.disabled(bundle.declaration().0.source))
        .map(|bundle| (Instant::now(), bundle))
        .collect();
    while !stop.remaining().is_zero() {
        let Some((due, bundle)) = schedule.iter_mut().min_by_key(|(due, _)| *due) else {
            break;
        };
        let wait = due.saturating_duration_since(Instant::now());
        if !wait.is_zero() {
            thread::park_timeout(wait);
            continue;
        }
        let (delay, result) = bundle.refresh_if_due(fetch, interval);
        *due = Instant::now() + delay;
        if !stop.remaining().is_zero() {
            let (spec, name, _) = bundle.declaration();
            report(spec.source, name, result);
        }
    }
}

fn report(
    source: biomcp_types::Source,
    bundle: &str,
    result: Result<Option<biomcp_fetch::BundleInfo>, RequestError>,
) {
    let (outcome, reason, status) = match result {
        Ok(None) => return,
        Ok(Some(_)) => ("published", serde_json::Value::Null, None),
        Err(RequestError::Source(error)) => ("failed", json!(error.reason), error.status),
        Err(_) => ("failed", json!("local-error"), None),
    };
    log(json!({
        "event": "hosted_bundle_refresh",
        "outcome": outcome,
        "source": source,
        "bundle": bundle,
        "reason": reason,
        "http_status": status,
    }));
}

fn log(event: serde_json::Value) {
    // Diagnostics cannot interfere with serving or replacing a bundle.
    let _ = writeln!(io::stderr().lock(), "{event}");
}
