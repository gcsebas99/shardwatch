//! Acceptance tests for exercise 05. Do not edit: these are the spec.

use std::collections::HashSet;
use std::path::PathBuf;

use shardwatch::audit::{find_handoff_mismatches, Mismatch};
use shardwatch::ingest::{merge_streams, parse_files_parallel, parse_files_sequential};
use shardwatch::pipeline::run_pipeline;
use shardwatch::stats::{gold_earned_parallel, gold_earned_sequential};
use shardwatch::{parse_line, summarize, Event};

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(format!("{}/../tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR")))
}

fn real_shards() -> Vec<PathBuf> {
    let dir = format!("{}/../../../data/shards", env!("CARGO_MANIFEST_DIR"));
    (0..12).map(|s| PathBuf::from(format!("{dir}/shard-{s:02}.log"))).collect()
}

fn ev(line: &str) -> Event {
    parse_line(line).unwrap()
}

fn sorted_concat(streams: &[Vec<Event>]) -> Vec<Event> {
    let mut all = streams.concat();
    all.sort_by_key(|e| (e.tick, e.shard, e.seq));
    all
}

// ---------------------------------------------------------------- ingest

#[test]
fn parallel_parse_matches_sequential() {
    let paths = real_shards();
    let seq = parse_files_sequential(&paths).unwrap();
    let par = parse_files_parallel(&paths).unwrap();
    assert_eq!(seq, par);
}

#[test]
fn parallel_parse_keeps_input_order() {
    let mut paths = real_shards();
    paths.reverse();
    let par = parse_files_parallel(&paths).unwrap();
    let got: Vec<&PathBuf> = par.iter().map(|f| &f.path).collect();
    let want: Vec<&PathBuf> = paths.iter().collect();
    assert_eq!(got, want);
}

#[test]
fn parallel_parse_reports_missing_files() {
    let paths = vec![fixture("dupe-shard-1.log"), fixture("nope.log"), fixture("dupe-shard-2.log")];
    let err = parse_files_parallel(&paths).unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::NotFound);
}

#[test]
fn parallel_parse_of_nothing() {
    assert!(parse_files_parallel(&[]).unwrap().is_empty());
}

#[test]
fn merge_small_streams_with_ties() {
    let a = vec![
        ev("tick=1 shard=3 seq=1 LOGOUT player=A"),
        ev("tick=1 shard=3 seq=2 LOGOUT player=B"),
        ev("tick=4 shard=3 seq=3 LOGOUT player=C"),
    ];
    let b = vec![ev("tick=1 shard=1 seq=1 LOGOUT player=D"), ev("tick=9 shard=1 seq=2 LOGOUT player=E")];
    let c = vec![];
    let d = vec![ev("tick=4 shard=2 seq=7 LOGOUT player=F")];
    let streams = vec![a, b, c, d];
    let expected = sorted_concat(&streams);
    let merged = merge_streams(streams);
    let order: Vec<(u64, u8, u64)> = merged.iter().map(|e| (e.tick, e.shard, e.seq)).collect();
    assert_eq!(order, [(1, 1, 1), (1, 3, 1), (1, 3, 2), (4, 2, 7), (4, 3, 3), (9, 1, 2)]);
    assert_eq!(merged, expected);
}

#[test]
fn merge_edge_cases() {
    assert!(merge_streams(vec![]).is_empty());
    assert!(merge_streams(vec![vec![], vec![]]).is_empty());
    let one = vec![ev("tick=2 shard=0 seq=1 LOGOUT player=A")];
    assert_eq!(merge_streams(vec![one.clone()]), one);
}

#[test]
fn merge_real_shards() {
    let streams: Vec<Vec<Event>> =
        parse_files_sequential(&real_shards()).unwrap().into_iter().map(|f| f.events).collect();
    let expected = sorted_concat(&streams);
    assert_eq!(merge_streams(streams), expected);
}

// ---------------------------------------------------------------- pipeline

#[test]
fn pipeline_matches_summarize() {
    let paths = real_shards();
    let mut expected = shardwatch::pipeline::PipelineReport::default();
    for p in &paths {
        let s = summarize(&std::fs::read_to_string(p).unwrap());
        expected.lines += s.lines;
        expected.events += s.events;
        expected.malformed += s.malformed;
        for (k, v) in s.by_kind {
            *expected.by_kind.entry(k).or_default() += v;
        }
    }
    for (workers, batch) in [(1, 1), (3, 64), (8, 10_000), (0, 7)] {
        let got = run_pipeline(&paths, workers, batch).unwrap();
        assert_eq!(got, expected, "workers={workers} batch={batch}");
    }
}

#[test]
fn pipeline_reports_missing_files() {
    let paths = vec![fixture("dupe-shard-1.log"), fixture("nope.log")];
    let err = run_pipeline(&paths, 4, 2).unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::NotFound);
}

// ---------------------------------------------------------------- rayon

#[test]
fn rayon_matches_sequential() {
    let events: Vec<Event> =
        parse_files_sequential(&real_shards()).unwrap().into_iter().flat_map(|f| f.events).collect();
    let seq = gold_earned_sequential(&events);
    assert!(seq.len() > 100);
    assert_eq!(gold_earned_parallel(&events), seq);
    assert!(gold_earned_parallel(&[]).is_empty());
}

// ---------------------------------------------------------------- audit

#[test]
fn finds_the_planted_dupe_in_the_fixture() {
    let files = parse_files_sequential(&[fixture("dupe-shard-1.log"), fixture("dupe-shard-2.log")]).unwrap();
    let merged = merge_streams(files.into_iter().map(|f| f.events).collect());
    let found = find_handoff_mismatches(&merged);
    assert_eq!(
        found,
        [Mismatch {
            player: "Ash".into(),
            tick: 8,
            shard: 2,
            from_shard: 1,
            snapshot_tick: 3,
            carried: 1000,
            expected: 600,
        }]
    );
    assert_eq!(found[0].duped(), 400);
}

#[test]
fn honest_handoffs_are_not_mismatches() {
    let events = [
        ev("tick=1 shard=0 seq=1 LOGIN player=A gold=10"),
        ev("tick=2 shard=0 seq=2 KILL player=A target=wolf gold=5"),
        ev("tick=9 shard=1 seq=1 HANDOFF player=A from_shard=0 snapshot_tick=3 gold=15"),
    ];
    assert!(find_handoff_mismatches(&events).is_empty());
}

#[test]
fn negative_mismatches_are_reported_too() {
    let events = [
        ev("tick=1 shard=0 seq=1 LOGIN player=A gold=10"),
        ev("tick=9 shard=1 seq=1 HANDOFF player=A from_shard=0 snapshot_tick=3 gold=4"),
    ];
    let found = find_handoff_mismatches(&events);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].duped(), -6);
}

#[test]
fn the_real_data_has_exactly_one_dupe_pattern() {
    let files = parse_files_parallel(&real_shards()).unwrap();
    let merged = merge_streams(files.into_iter().map(|f| f.events).collect());
    let found = find_handoff_mismatches(&merged);
    assert!(!found.is_empty(), "there is a dupe in there somewhere");
    let players: HashSet<&str> = found.iter().map(|m| m.player.as_str()).collect();
    assert_eq!(players.len(), 1, "all mismatches belong to one player");
    assert!(found.iter().all(|m| m.duped() > 0), "and every one of them creates gold");
    // Who and how much? That's for you to print. Check it with tools/check_answer.py.
}
