use super::{TSV, cached, declared, support, sync_reply};
use biomcp_fetch::{Fetch, FetchConfig, Freshness, ScheduledBundle, ScheduledRefresh};
use std::{num::NonZeroU32, time::Duration};

#[test]
fn nonpositive_declarations_do_not_start_refresh_work() {
    for (fresh, interval) in [
        (Freshness::Days(0), None),
        (Freshness::Never, Some(Duration::from_secs(10))),
    ] {
        let server = support::Server::new();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("cache.sqlite");
        let fetch = cached(&path);
        let mut excluded = declared(&server);
        let mut active = declared(&server);
        active.name = "active";
        active.path = "/active";
        for bundle in [&excluded, &active] {
            sync_reply(&fetch, bundle, &server, 200, "", TSV).unwrap();
        }
        rusqlite::Connection::open(&path)
            .unwrap()
            .execute("UPDATE bundle SET fresh_until=0", [])
            .unwrap();
        excluded.fresh = fresh;

        let bundles: [&'static dyn ScheduledBundle; 2] =
            [Box::leak(Box::new(excluded)), Box::leak(Box::new(active))];
        let _scheduler = ScheduledRefresh::start(&fetch, bundles.into_iter(), interval).unwrap();
        let request = server
            .requests
            .recv_timeout(Duration::from_secs(15))
            .unwrap();
        assert!(
            request.text.starts_with("GET /active "),
            "scheduled a nonpositive declaration: {}",
            request.text
        );
        request.respond(200, "", TSV);
    }
}

#[test]
fn missing_bundle_recheck_uses_the_configured_delay() {
    let server = support::Server::new();
    let dir = tempfile::tempdir().unwrap();
    let bundle = declared(&server);
    let config = || FetchConfig {
        cache: Some(dir.path().join("cache.sqlite")),
        ..FetchConfig::default()
    };
    let fetch = Fetch::open(config()).unwrap();
    let (delay, result) = bundle.refresh_if_due(&fetch, None);
    assert_eq!(delay, Duration::from_secs(60));
    assert!(
        result.unwrap().is_none(),
        "first reads should acquire missing bundles"
    );

    let fetch = Fetch::open(FetchConfig {
        hosted_bundle_recheck_seconds: NonZeroU32::MIN,
        ..config()
    })
    .unwrap();
    let (delay, result) = bundle.refresh_if_due(&fetch, None);
    assert_eq!(delay, Duration::from_secs(1));
    assert!(
        result.unwrap().is_none(),
        "first reads should acquire missing bundles"
    );
}
