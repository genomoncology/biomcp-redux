//! Recording reads keep their source snapshot through a competing sync.
use super::*;

#[test]
fn recording_replay_replaces_warm_case_rows_once_and_ignores_user_cache() {
    let server = support::Server::new();
    let b = declared(&server);
    let dir = tempfile::tempdir().unwrap();
    let capture = dir.path().join("recordings");
    let path = dir.path().join("live.sqlite");
    let initial = cached(&path);
    sync_reply(&initial, &b, &server, 200, "", TSV).unwrap();
    let record = Fetch::open(FetchConfig {
        cache: Some(path.clone()),
        mode: biomcp_fetch::Mode::Record {
            dir: capture.clone(),
        },
        ..Default::default()
    })
    .unwrap();
    record_while_cache_refreshes(&server, &b, &initial, &record);
    drop(record);
    let case = biomcp_fetch::ReplayCache::temporary().unwrap();
    let recording = recording_path(&capture);
    for round in 0..2 {
        if round == 1 {
            replace_recorded_body(&recording, TSV);
        }
        let replay = Fetch::open(FetchConfig {
            cache: Some(dir.path().join("must-not-exist.sqlite")),
            mode: biomcp_fetch::Mode::Replay {
                dir: capture.clone(),
            },
            replay_cache: Some(case.clone()),
            ..Default::default()
        })
        .unwrap();
        let leg = replay.leg(b.spec, replay.deadline(Duration::from_secs(5)));
        let (present, absent) = if round == 0 {
            ("NEW", "BRAF")
        } else {
            ("BRAF", "NEW")
        };
        assert_eq!(
            leg.rows(&b, Find::Exact(KeyKind::Symbol, present))
                .unwrap()
                .len(),
            1
        );
        assert!(
            leg.rows(&b, Find::Exact(KeyKind::Symbol, absent))
                .unwrap()
                .is_empty()
        );
        assert!(!dir.path().join("must-not-exist.sqlite").exists());
    }
    let offline = Fetch::open(FetchConfig {
        mode: biomcp_fetch::Mode::Offline,
        replay_cache: Some(case),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(
        offline
            .leg(b.spec, offline.deadline(Duration::from_secs(1)))
            .rows(&b, Find::Prefix(KeyKind::Symbol, ""))
            .unwrap()
            .len(),
        1
    );
    assert!(server.requests.try_recv().is_err());
}

fn record_while_cache_refreshes(
    server: &support::Server,
    b: &Bundle<Gene>,
    initial: &Fetch,
    record: &Fetch,
) {
    let leg = record.leg(b.spec, record.deadline(Duration::from_secs(30)));
    std::thread::scope(|scope| {
        let call = scope.spawn(|| leg.rows(b, Find::Exact(KeyKind::Symbol, "NEW")));
        let request = server.next();
        assert!(!request.text.to_ascii_lowercase().contains("if-"));
        request.respond(200, "", "symbol\tband\tname\nNEW\t9p\t\"tab\\line\"\n");
        assert_eq!(call.join().unwrap().unwrap().len(), 1);
    });
    let live = initial.leg(b.spec, initial.deadline(Duration::from_secs(30)));
    assert_eq!(
        live.rows(b, Find::Exact(KeyKind::Symbol, "NEW"))
            .unwrap()
            .len(),
        1,
        "the recording must publish its first download to the ordinary cache"
    );
    sync_reply(initial, b, server, 200, "", TSV).unwrap();
    assert_eq!(
        leg.rows(b, Find::Exact(KeyKind::Symbol, "NEW"))
            .unwrap()
            .len(),
        1,
        "the recording must keep returning the recorded rows after a separate sync"
    );
    assert_eq!(
        live.rows(b, Find::Exact(KeyKind::Symbol, "BRAF"))
            .unwrap()
            .len(),
        1,
        "the recording must leave the independently published rows in the ordinary cache"
    );
}
