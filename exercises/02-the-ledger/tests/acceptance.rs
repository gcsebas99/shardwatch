//! Acceptance tests for exercise 02. Do not edit: these are the spec.

use shardwatch::ledger::{Ledger, LedgerError};
use shardwatch::view::{busiest_players, RawEvent};
use shardwatch::{parse_line, Event};

fn fixture(name: &str) -> String {
    let path = format!("{}/../tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"))
}

fn ev(line: &str) -> Event {
    parse_line(line).unwrap_or_else(|e| panic!("bad test line {line:?}: {e}"))
}

fn ledger_from(text: &str) -> Ledger {
    let mut ledger = Ledger::new();
    for line in text.lines() {
        if let Ok(event) = parse_line(line) {
            ledger.apply(&event).unwrap_or_else(|e| panic!("unexpected ledger error on {line:?}: {e}"));
        }
    }
    ledger
}

/// True if `inner` points somewhere inside `outer` (i.e. it was borrowed, not copied).
fn borrowed_from(inner: &str, outer: &str) -> bool {
    let start = outer.as_ptr() as usize;
    let end = start + outer.len();
    let p = inner.as_ptr() as usize;
    p >= start && p + inner.len() <= end
}

// ---------------------------------------------------------------- ledger

#[test]
fn replays_a_shard() {
    let ledger = ledger_from(&fixture("shard.log"));
    assert_eq!(ledger.len(), 3);
    assert!(!ledger.is_empty());

    let brimir = ledger.player("Brimir").expect("Brimir exists");
    assert_eq!(brimir.gold, 300 + 12 - 15 - 40);
    assert!(!brimir.online);
    assert_eq!(brimir.event_count, 6);
    assert_eq!(brimir.last_tick, 10);

    let calwyn = ledger.player("Calwyn").unwrap();
    assert_eq!(calwyn.gold, 120 + 400 + 30 - 50);
    assert_eq!(calwyn.zone.as_deref(), Some("gloomwood"));
    assert!(calwyn.online);
    assert_eq!(calwyn.event_count, 6);

    let orsa = ledger.player("Orsa").unwrap();
    assert_eq!(orsa.gold, 900 - 400 + 50);
    assert_eq!(orsa.last_tick, 11);

    assert_eq!(ledger.total_gold(), 257 + 500 + 550);
    assert!(ledger.player("Nobody").is_none());
}

#[test]
fn login_and_handoff_set_the_balance() {
    let mut l = Ledger::new();
    l.apply(&ev("tick=1 shard=0 seq=1 LOGIN player=A gold=10")).unwrap();
    l.apply(&ev("tick=2 shard=0 seq=2 KILL player=A target=wolf gold=5")).unwrap();
    l.apply(&ev("tick=3 shard=0 seq=3 HANDOFF player=A from_shard=3 snapshot_tick=2 gold=99")).unwrap();
    assert_eq!(l.player("A").unwrap().gold, 99);
    l.apply(&ev("tick=4 shard=0 seq=4 LOGOUT player=A")).unwrap();
    l.apply(&ev("tick=5 shard=0 seq=5 LOGIN player=A gold=7")).unwrap();
    let a = l.player("A").unwrap();
    assert_eq!(a.gold, 7);
    assert!(a.online);
    assert_eq!(a.event_count, 5);
}

#[test]
fn unknown_players_are_rejected() {
    let mut l = Ledger::new();
    let err = l.apply(&ev("tick=9 shard=0 seq=1 KILL player=Ghost target=wolf gold=5")).unwrap_err();
    assert_eq!(err, LedgerError::UnknownPlayer { player: "Ghost".into(), tick: 9 });
    assert!(err.to_string().contains("Ghost"));
    assert!(l.is_empty(), "a failed apply must not create players");
}

#[test]
fn trades_need_both_sides_and_enough_gold() {
    let mut l = Ledger::new();
    l.apply(&ev("tick=1 shard=0 seq=1 LOGIN player=A gold=10")).unwrap();
    let err = l.apply(&ev("tick=2 shard=0 seq=2 TRADE id=1 from=A to=B gold=5")).unwrap_err();
    assert_eq!(err, LedgerError::UnknownPlayer { player: "B".into(), tick: 2 });

    l.apply(&ev("tick=3 shard=0 seq=3 LOGIN player=B gold=0")).unwrap();
    let err = l.apply(&ev("tick=4 shard=0 seq=4 TRADE id=2 from=A to=B gold=11")).unwrap_err();
    assert_eq!(err, LedgerError::InsufficientGold { player: "A".into(), tick: 4, has: 10, needs: 11 });
    assert!(err.to_string().contains('A'));
}

#[test]
fn failed_events_leave_the_ledger_untouched() {
    let mut l = Ledger::new();
    l.apply(&ev("tick=1 shard=0 seq=1 LOGIN player=A gold=10")).unwrap();
    l.apply(&ev("tick=1 shard=0 seq=2 LOGIN player=B gold=3")).unwrap();
    let before_a = l.player("A").unwrap().clone();
    let before_b = l.player("B").unwrap().clone();

    assert!(l.apply(&ev("tick=5 shard=0 seq=3 TRADE id=1 from=B to=A gold=4")).is_err());
    assert!(l.apply(&ev("tick=6 shard=0 seq=4 VENDOR_BUY player=B item=x qty=1 gold=4")).is_err());
    assert!(l.apply(&ev("tick=7 shard=0 seq=5 CRAFT player=B item=x cost=4")).is_err());

    assert_eq!(l.player("A").unwrap(), &before_a);
    assert_eq!(l.player("B").unwrap(), &before_b);
}

#[test]
fn trading_with_yourself_is_a_counted_no_op() {
    let mut l = Ledger::new();
    l.apply(&ev("tick=1 shard=0 seq=1 LOGIN player=A gold=10")).unwrap();
    l.apply(&ev("tick=2 shard=0 seq=2 TRADE id=1 from=A to=A gold=10")).unwrap();
    let a = l.player("A").unwrap();
    assert_eq!(a.gold, 10);
    assert_eq!(a.event_count, 2);
    assert_eq!(a.last_tick, 2);
}

#[test]
fn richest_is_sorted_and_borrowed() {
    let mut l = Ledger::new();
    for (i, (name, gold)) in [("Cy", 50), ("Al", 70), ("Bo", 70), ("Di", 10)].iter().enumerate() {
        l.apply(&ev(&format!("tick=1 shard=0 seq={i} LOGIN player={name} gold={gold}"))).unwrap();
    }
    let names: Vec<&str> = l.richest(3).iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["Al", "Bo", "Cy"]);
    assert_eq!(l.richest(10).len(), 4);
    assert!(l.richest(0).is_empty());

    // Borrowed, not cloned: the reference points at the player stored in the ledger.
    let top = l.richest(1)[0];
    assert!(std::ptr::eq(top, l.player("Al").unwrap()));
}

#[test]
fn zone_queries_and_online_list() {
    let ledger = ledger_from(&fixture("shard.log"));
    let mut in_gloomwood: Vec<&str> = ledger.in_zone("gloomwood").map(|p| p.name.as_str()).collect();
    in_gloomwood.sort();
    assert_eq!(in_gloomwood, ["Calwyn", "Orsa"]);
    assert_eq!(ledger.in_zone("frostgate").count(), 0);
    assert_eq!(ledger.online_players(), ["Calwyn", "Orsa"]);
}

#[test]
fn in_zone_borrows_the_zone_name_only_briefly() {
    // The zone name comes from a temporary String. This compiles only if `in_zone`'s
    // signature lets the iterator be used while the String is alive.
    let ledger = ledger_from(&fixture("shard.log"));
    let count = {
        let zone = String::from("gloomwood");
        ledger.in_zone(&zone).count()
    };
    assert_eq!(count, 2);
}

#[test]
fn replays_every_real_shard_without_errors() {
    for shard in 0..12 {
        let path = format!("{}/../../../data/shards/shard-{shard:02}.log", env!("CARGO_MANIFEST_DIR"));
        let text = std::fs::read_to_string(&path).expect("run tools/generate_logs.py if data/ is missing");
        let ledger = ledger_from(&text);
        assert!(ledger.len() > 10, "shard {shard} has too few players");
    }
}

// ---------------------------------------------------------------- borrowed views

#[test]
fn raw_event_borrows_from_the_line() {
    let line = String::from("tick=4 shard=2 seq=9 CHAT player=Orsa channel=guild msg=\"raid at nine\"");
    let raw = RawEvent::parse(&line).expect("parses");
    assert_eq!((raw.tick, raw.shard, raw.seq), (4, 2, 9));
    assert_eq!(raw.kind, "CHAT");
    assert_eq!(raw.get("msg"), Some("raid at nine"));
    assert_eq!(raw.get("nope"), None);
    assert_eq!(raw.fields.len(), 3);
    for (k, v) in &raw.fields {
        assert!(borrowed_from(k, &line) && borrowed_from(v, &line), "{k}={v} was copied");
    }
    assert!(borrowed_from(raw.kind, &line));
}

#[test]
fn raw_event_value_outlives_the_raw_event() {
    let line = "tick=1 shard=0 seq=1 KILL player=Brimir target=drake gold=40";
    let player: &str = {
        let raw = RawEvent::parse(line).unwrap();
        raw.get("player").unwrap()
    }; // `raw` is gone, but the &str borrows from `line`, not from `raw`.
    assert_eq!(player, "Brimir");
}

#[test]
fn raw_event_players() {
    let t = RawEvent::parse("tick=1 shard=0 seq=1 TRADE id=1 from=A to=B gold=3").unwrap();
    assert_eq!(t.players(), ["A", "B"]);
    let k = RawEvent::parse("tick=1 shard=0 seq=1 KILL player=C target=wolf gold=1").unwrap();
    assert_eq!(k.players(), ["C"]);
    // kinds are not validated by RawEvent
    let odd = RawEvent::parse("tick=1 shard=0 seq=1 DANCE player=D").unwrap();
    assert_eq!(odd.players(), ["D"]);
}

#[test]
fn raw_event_rejects_malformed_lines() {
    for line in ["", "garbage", "tick=x shard=0 seq=1 KILL", "tick=1 shard=0 seq=1", "tick=1 shard=0 seq=1 CHAT msg=\"open"] {
        assert!(RawEvent::parse(line).is_none(), "{line:?} should be rejected");
    }
}

#[test]
fn busiest_players_counts_without_copying() {
    let text = fixture("shard.log");
    let top = busiest_players(&text, 3);
    assert_eq!(top, [("Brimir", 6), ("Calwyn", 6), ("Orsa", 4)]);
    for (name, _) in &top {
        assert!(borrowed_from(name, &text), "{name} was copied");
    }
}
