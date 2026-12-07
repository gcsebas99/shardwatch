//! Acceptance tests for exercise 07. Do not edit: these are the spec.
//! The UI itself isn't tested; everything it relies on is.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use shardwatch::model::Snapshot;
use shardwatch::source::{fetch_snapshot, load_snapshot_file, spawn_loader, Source, SourceMessage};
use shardwatch::state::{DashboardState, SortBy, Stats, Status};

fn fixture_path() -> std::path::PathBuf {
    format!("{}/../tests/fixtures/snapshot.json", env!("CARGO_MANIFEST_DIR")).into()
}

fn snapshot() -> Snapshot {
    load_snapshot_file(&fixture_path()).expect("fixture loads")
}

fn loaded() -> DashboardState {
    let mut s = DashboardState::new();
    s.handle(SourceMessage::Loaded(snapshot()));
    s
}

fn names(state: &DashboardState) -> Vec<&str> {
    state.visible_players().iter().map(|p| p.name.as_str()).collect()
}

// ---------------------------------------------------------------- source

#[test]
fn loads_a_snapshot_file() {
    let s = snapshot();
    assert_eq!(s.players.len(), 5);
    assert_eq!(s.alerts.len(), 3);
    assert_eq!(s.mismatches[0].duped, 400);
    assert_eq!(s.supply.len(), 5);
}

#[test]
fn file_errors_mention_the_path() {
    let err = load_snapshot_file("/no/such/snapshot.json".as_ref()).unwrap_err();
    assert!(format!("{err:#}").contains("/no/such/snapshot.json"), "got: {err:#}");

    let dir = std::env::temp_dir().join(format!("sw-bad-{}.json", std::process::id()));
    std::fs::write(&dir, "{\"players\": 42}").unwrap();
    let err = load_snapshot_file(&dir).unwrap_err();
    assert!(format!("{err:#}").contains(&dir.display().to_string()), "got: {err:#}");
    let _ = std::fs::remove_file(dir);
}

#[test]
fn the_shipped_offline_snapshot_is_valid() {
    let path = format!("{}/assets/snapshot.json", env!("CARGO_MANIFEST_DIR"));
    let s = load_snapshot_file(path.as_ref()).expect("assets/snapshot.json loads");
    assert!(s.players.len() > 100);
}

#[test]
fn unreachable_api_is_an_error_not_a_hang() {
    // Port 9 ("discard") is closed on basically every machine: connection refused.
    let started = std::time::Instant::now();
    assert!(fetch_snapshot("http://127.0.0.1:9").is_err());
    assert!(started.elapsed() < Duration::from_secs(15));
}

#[test]
fn loader_runs_in_the_background_and_reports() {
    let pokes = Arc::new(AtomicUsize::new(0));
    let p = Arc::clone(&pokes);
    let rx = spawn_loader(Source::File(fixture_path()), move || {
        p.fetch_add(1, Ordering::SeqCst);
    });
    let first = rx.recv_timeout(Duration::from_secs(5)).expect("a first message");
    assert_eq!(first, SourceMessage::Loading);
    match rx.recv_timeout(Duration::from_secs(5)).expect("a second message") {
        SourceMessage::Loaded(s) => assert_eq!(s, snapshot()),
        other => panic!("expected Loaded, got {other:?}"),
    }
    assert!(rx.recv_timeout(Duration::from_millis(500)).is_err(), "exactly two messages");
    assert_eq!(pokes.load(Ordering::SeqCst), 2, "on_message after each send");
}

#[test]
fn loader_reports_failures() {
    let rx = spawn_loader(Source::File("/no/such/file.json".into()), || {});
    assert_eq!(rx.recv_timeout(Duration::from_secs(5)).unwrap(), SourceMessage::Loading);
    match rx.recv_timeout(Duration::from_secs(5)).unwrap() {
        SourceMessage::Failed(msg) => assert!(msg.contains("/no/such/file.json"), "got: {msg}"),
        other => panic!("expected Failed, got {other:?}"),
    }
}

// ---------------------------------------------------------------- state: lifecycle

#[test]
fn starts_idle_and_empty() {
    let s = DashboardState::new();
    assert_eq!(s.status, Status::Idle);
    assert!(s.visible_players().is_empty());
    assert!(s.supply_points().is_empty());
    assert!(s.biggest_jumps(3).is_empty());
    assert_eq!(s.stats(), None);
}

#[test]
fn loading_and_failures_keep_the_old_snapshot() {
    let mut s = loaded();
    assert_eq!(s.status, Status::Ready);
    s.handle(SourceMessage::Loading);
    assert_eq!(s.status, Status::Loading);
    assert_eq!(s.visible_players().len(), 5, "still showing old data while loading");
    s.handle(SourceMessage::Failed("api down".into()));
    assert_eq!(s.status, Status::Error("api down".into()));
    assert_eq!(s.visible_players().len(), 5);
}

#[test]
fn reload_clears_a_selection_that_disappeared() {
    let mut s = loaded();
    assert!(s.select("Cy"));
    let mut next = snapshot();
    next.players.retain(|p| p.name != "Cy");
    s.handle(SourceMessage::Loaded(next.clone()));
    assert_eq!(s.selected, None);

    assert!(s.select("Ash"));
    s.handle(SourceMessage::Loaded(next));
    assert_eq!(s.selected.as_deref(), Some("Ash"), "still exists: keep it");
}

// ---------------------------------------------------------------- state: players

#[test]
fn default_sort_is_gold_then_name() {
    let s = loaded();
    assert_eq!(names(&s), ["Dee", "Ash", "Bo", "Bob", "Cy"]);
}

#[test]
fn filters_combine() {
    let mut s = loaded();
    s.filters.sort = SortBy::Name;
    assert_eq!(names(&s), ["Ash", "Bo", "Bob", "Cy", "Dee"]);
    s.filters.search = "  bO ".into();
    assert_eq!(names(&s), ["Bo", "Bob"]);
    s.filters.online_only = true;
    assert_eq!(names(&s), ["Bo"]);
    s.filters = Default::default();
    s.filters.min_gold = 990;
    assert_eq!(names(&s), ["Dee", "Ash"]);
}

#[test]
fn selection() {
    let mut s = loaded();
    assert!(s.selected_player().is_none());
    assert!(s.alerts_for_selected().is_empty());
    assert!(!s.select("Nobody"));
    assert_eq!(s.selected, None);
    assert!(s.select("Dee"));
    assert_eq!(s.selected_player().unwrap().gold, 2400);
    let ticks: Vec<u64> = s.alerts_for_selected().iter().map(|a| a.tick).collect();
    assert_eq!(ticks, [4, 6]);
    assert!(s.mismatches_for_selected().is_empty());
    assert!(s.select("Ash"));
    assert_eq!(s.mismatches_for_selected().len(), 1);
    assert!(!s.select("bo"), "exact names only");
    assert_eq!(s.selected.as_deref(), Some("Ash"), "a failed select changes nothing");
}

// ---------------------------------------------------------------- state: economy

#[test]
fn supply_series() {
    let s = loaded();
    assert_eq!(
        s.supply_points(),
        [[0.0, 1000.0], [500.0, 1500.0], [1000.0, 1400.0], [1500.0, 2400.0], [2000.0, 2900.0]]
    );
    assert_eq!(s.biggest_jumps(2), [(1500, 1000), (500, 500)]);
    assert_eq!(s.biggest_jumps(10), [(1500, 1000), (500, 500), (2000, 500)], "no decreases");
}

#[test]
fn headline_stats() {
    let s = loaded();
    assert_eq!(s.stats(), Some(Stats { players: 5, online: 3, total_gold: 990 + 505 + 60 + 2400 + 505, duped_gold: 400 }));
}
