//! Acceptance tests for exercise 01. Do not edit: these are the spec.
//! Run with `cargo test` from your `solution/` folder.

use shardwatch::{parse_line, summarize, Event, EventKind, ParseError};

fn fixture(name: &str) -> String {
    let path = format!("{}/../tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"))
}

fn ok(line: &str) -> Event {
    parse_line(line).unwrap_or_else(|e| panic!("expected {line:?} to parse, got {e:?}"))
}

fn err(line: &str) -> ParseError {
    match parse_line(line) {
        Ok(ev) => panic!("expected {line:?} to fail, got {ev:?}"),
        Err(e) => e,
    }
}

// ---------------------------------------------------------------- happy paths

#[test]
fn parses_header() {
    let ev = ok("tick=1042 shard=4 seq=377 LOGOUT player=Brimir");
    assert_eq!(ev.tick, 1042);
    assert_eq!(ev.shard, 4);
    assert_eq!(ev.seq, 377);
    assert_eq!(ev.kind, EventKind::Logout { player: "Brimir".into() });
}

#[test]
fn parses_every_kind() {
    let cases = [
        ("LOGIN player=A gold=5", EventKind::Login { player: "A".into(), gold: 5 }),
        ("LOGOUT player=A", EventKind::Logout { player: "A".into() }),
        (
            "ZONE player=A from=frostgate to=emberfall",
            EventKind::Zone { player: "A".into(), from: "frostgate".into(), to: "emberfall".into() },
        ),
        (
            "KILL player=A target=drake gold=44",
            EventKind::Kill { player: "A".into(), target: "drake".into(), gold: 44 },
        ),
        (
            "LOOT player=A item=moonpetal qty=3",
            EventKind::Loot { player: "A".into(), item: "moonpetal".into(), qty: 3 },
        ),
        (
            "VENDOR_SELL player=A item=bread qty=2 gold=8",
            EventKind::VendorSell { player: "A".into(), item: "bread".into(), qty: 2, gold: 8 },
        ),
        (
            "VENDOR_BUY player=A item=torch qty=1 gold=9",
            EventKind::VendorBuy { player: "A".into(), item: "torch".into(), qty: 1, gold: 9 },
        ),
        (
            "CRAFT player=A item=oak_bow cost=70",
            EventKind::Craft { player: "A".into(), item: "oak_bow".into(), cost: 70 },
        ),
        (
            "TRADE id=9 from=A to=B gold=100",
            EventKind::Trade { id: 9, from: "A".into(), to: "B".into(), gold: 100 },
        ),
        (
            "HANDOFF player=A from_shard=11 snapshot_tick=90 gold=1234",
            EventKind::Handoff { player: "A".into(), from_shard: 11, snapshot_tick: 90, gold: 1234 },
        ),
        (
            "CHAT player=A channel=world msg=\"lfg dunmere keep\"",
            EventKind::Chat { player: "A".into(), channel: "world".into(), msg: "lfg dunmere keep".into() },
        ),
    ];
    for (body, expected) in cases {
        let line = format!("tick=1 shard=0 seq=1 {body}");
        assert_eq!(ok(&line).kind, expected, "line: {line}");
    }
}

#[test]
fn field_order_does_not_matter() {
    let ev = ok("tick=1 shard=0 seq=1 TRADE gold=7 to=B id=3 from=A");
    assert_eq!(ev.kind, EventKind::Trade { id: 3, from: "A".into(), to: "B".into(), gold: 7 });
}

#[test]
fn unknown_extra_fields_are_ignored() {
    let ev = ok("tick=1 shard=0 seq=1 KILL player=A target=wolf gold=3 crit=true region=eu");
    assert_eq!(ev.kind, EventKind::Kill { player: "A".into(), target: "wolf".into(), gold: 3 });
}

#[test]
fn quoted_message_can_sit_anywhere() {
    let ev = ok("tick=1 shard=0 seq=1 CHAT msg=\"gg  everyone\" player=A channel=party");
    assert_eq!(
        ev.kind,
        EventKind::Chat { player: "A".into(), channel: "party".into(), msg: "gg  everyone".into() }
    );
}

#[test]
fn empty_quoted_message() {
    let ev = ok("tick=1 shard=0 seq=1 CHAT player=A channel=party msg=\"\"");
    assert!(matches!(ev.kind, EventKind::Chat { ref msg, .. } if msg.is_empty()));
}

#[test]
fn tolerates_surrounding_whitespace() {
    let ev = ok("  tick=1 shard=0 seq=1 LOGOUT player=A \r");
    assert_eq!(ev.kind, EventKind::Logout { player: "A".into() });
}

#[test]
fn kind_names_round_trip() {
    let names = [
        "LOGIN", "LOGOUT", "ZONE", "KILL", "LOOT", "VENDOR_SELL", "VENDOR_BUY", "CRAFT", "TRADE",
        "HANDOFF", "CHAT",
    ];
    let bodies = [
        "player=A gold=1",
        "player=A",
        "player=A from=x to=y",
        "player=A target=t gold=1",
        "player=A item=i qty=1",
        "player=A item=i qty=1 gold=1",
        "player=A item=i qty=1 gold=1",
        "player=A item=i cost=1",
        "id=1 from=A to=B gold=1",
        "player=A from_shard=1 snapshot_tick=1 gold=1",
        "player=A channel=c msg=\"m\"",
    ];
    for (name, body) in names.iter().zip(bodies) {
        let ev = ok(&format!("tick=1 shard=0 seq=1 {name} {body}"));
        assert_eq!(ev.kind.name(), *name);
    }
}

// ---------------------------------------------------------------- errors

#[test]
fn empty_lines() {
    assert_eq!(err(""), ParseError::Empty);
    assert_eq!(err("   \t "), ParseError::Empty);
}

#[test]
fn header_problems() {
    assert_eq!(err("!!! shard 4 watchdog !!!"), ParseError::MissingField("tick"));
    assert_eq!(err("tick=5"), ParseError::MissingField("shard"));
    assert_eq!(err("tick=5 shard=1 LOGOUT player=A"), ParseError::MissingField("seq"));
    assert_eq!(
        err("tick= shard=3 seq=1 LOGOUT player=A"),
        ParseError::InvalidNumber { field: "tick", value: String::new() }
    );
    assert_eq!(
        err("tick=5 shard=99x seq=1 LOGOUT player=A"),
        ParseError::InvalidNumber { field: "shard", value: "99x".into() }
    );
    // 300 doesn't fit in a u8
    assert_eq!(
        err("tick=5 shard=300 seq=1 LOGOUT player=A"),
        ParseError::InvalidNumber { field: "shard", value: "300".into() }
    );
    assert_eq!(err("tick=5 shard=1 seq=1"), ParseError::MissingKind);
}

#[test]
fn body_problems() {
    assert_eq!(err("tick=1 shard=0 seq=1 TRAED from=A to=B gold=1"), ParseError::UnknownKind("TRAED".into()));
    assert_eq!(err("tick=1 shard=0 seq=1 LOGIN gold=100"), ParseError::MissingField("player"));
    assert_eq!(
        err("tick=1 shard=0 seq=1 KILL player=A target=wolf gold=lots"),
        ParseError::InvalidNumber { field: "gold", value: "lots".into() }
    );
    assert_eq!(
        err("tick=1 shard=0 seq=1 VENDOR_SELL player=A item=bread qty=-2 gold=4"),
        ParseError::InvalidNumber { field: "qty", value: "-2".into() }
    );
    assert_eq!(err("tick=1 shard=0 seq=1 LOGOUT player=A oops"), ParseError::BadToken("oops".into()));
    assert_eq!(
        err("tick=1 shard=0 seq=1 CHAT player=A channel=world msg=\"unterminated"),
        ParseError::UnterminatedQuote
    );
}

#[test]
fn errors_have_helpful_messages() {
    let msg = ParseError::MissingField("player").to_string();
    assert!(msg.contains("player"), "message should mention the field: {msg}");
    let msg = ParseError::InvalidNumber { field: "gold", value: "lots".into() }.to_string();
    assert!(msg.contains("gold") && msg.contains("lots"), "got: {msg}");
    let msg = ParseError::UnknownKind("TRAED".into()).to_string();
    assert!(msg.contains("TRAED"), "got: {msg}");
}

// ---------------------------------------------------------------- summary

#[test]
fn summarizes_fixture() {
    let s = summarize(&fixture("sample.log"));
    assert_eq!(s.lines, 17);
    assert_eq!(s.events, 13);
    assert_eq!(s.malformed, 4);
    assert_eq!(s.first_tick, Some(10));
    assert_eq!(s.last_tick, Some(22));
    let expected: Vec<(&str, usize)> = vec![
        ("CHAT", 1),
        ("CRAFT", 1),
        ("HANDOFF", 1),
        ("KILL", 2),
        ("LOGIN", 2),
        ("LOGOUT", 1),
        ("LOOT", 1),
        ("TRADE", 1),
        ("VENDOR_BUY", 1),
        ("VENDOR_SELL", 1),
        ("ZONE", 1),
    ];
    let got: Vec<(&str, usize)> = s.by_kind.iter().map(|(k, v)| (*k, *v)).collect();
    assert_eq!(got, expected);
}

#[test]
fn summarizes_empty_input() {
    let s = summarize("");
    assert_eq!(s.lines, 0);
    assert_eq!(s.events, 0);
    assert_eq!(s.first_tick, None);
    assert!(s.by_kind.is_empty());
}

#[test]
fn survives_the_real_data() {
    // The real shard logs live in data/shards at the repo root.
    let path = format!("{}/../../../data/shards/shard-04.log", env!("CARGO_MANIFEST_DIR"));
    let input = std::fs::read_to_string(&path).expect("run tools/generate_logs.py if data/ is missing");
    let s = summarize(&input);
    assert_eq!(s.events + s.malformed, s.lines);
    assert!(s.events > 1_000, "expected thousands of events, got {}", s.events);
    assert!(s.malformed < s.lines / 50, "too many malformed lines: {}", s.malformed);
}
