use super::ScheduledRefresh;
use crate::{
    Bundle, Destinations, Fetch, FetchConfig, Freshness, KeyUse, Keys, Quota, Rate, Row, RowFormat,
    ScheduledBundle, SourceKey, SourceSpec, Terms,
};
use biomcp_types::{Source, Use};
use std::{marker::PhantomData, time::Duration};

#[derive(serde::Deserialize)]
struct TestRow;

impl Row for TestRow {
    fn keys(&self) -> Keys {
        Keys {
            exact: Vec::new(),
            words: Vec::new(),
        }
    }
}

const SPEC: SourceSpec = SourceSpec {
    destinations: Destinations::Primary,
    user_agent: None,
    source: Source::PubMed,
    terms: Terms {
        name: "Synthetic test data",
        url: "https://example.test/terms",
        usage: Use::Open,
    },
    base: "https://example.test",
    key: KeyUse::None,
    quota: &Quota::new(
        SourceKey::declare("schedule-test"),
        Rate::per_second(1),
        None,
        1,
    ),
    deadline: Duration::from_secs(15),
    command_budget: None,
};

const fn declared(fresh: Freshness) -> Bundle<TestRow> {
    Bundle {
        spec: &SPEC,
        name: "test-bundle",
        path: "/bundle",
        format: RowFormat::Tsv,
        fresh,
        row: PhantomData,
    }
}

#[test]
fn nonpositive_declarations_do_not_start_refresh_work() -> Result<(), Box<dyn std::error::Error>> {
    static NEVER: Bundle<TestRow> = declared(Freshness::Never);
    static ZERO: Bundle<TestRow> = declared(Freshness::Days(0));
    let fetch = Fetch::open(FetchConfig::default())?;
    let bundles: [&'static dyn ScheduledBundle; 2] = [&NEVER, &ZERO];
    for interval in [None, Some(Duration::from_secs(10))] {
        let scheduler = ScheduledRefresh::start(&fetch, bundles.into_iter(), interval)?;
        assert!(
            scheduler.worker.is_none(),
            "scheduled a nonpositive declaration with override {interval:?}"
        );
    }
    Ok(())
}

#[test]
fn missing_bundle_recheck_uses_the_configured_delay() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let bundle = declared(Freshness::Days(1));
    let config = || FetchConfig {
        cache: Some(dir.path().join("cache.sqlite")),
        ..FetchConfig::default()
    };
    let fetch = Fetch::open(config())?;
    let (delay, result) = bundle.refresh_if_due(&fetch, None);
    assert_eq!(delay, Duration::from_secs(60));
    assert!(
        result?.is_none(),
        "first reads should acquire missing bundles"
    );

    let fetch = Fetch::open(FetchConfig {
        hosted_bundle_recheck_seconds: std::num::NonZeroU32::MIN,
        ..config()
    })?;
    let (delay, result) = bundle.refresh_if_due(&fetch, None);
    assert_eq!(delay, Duration::from_secs(1));
    assert!(
        result?.is_none(),
        "first reads should acquire missing bundles"
    );
    Ok(())
}
