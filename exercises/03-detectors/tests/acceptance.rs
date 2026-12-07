//! Acceptance tests for exercise 03. Do not edit: these are the spec.

use shardwatch::config::{default_detectors, parse_detector, ConfigError, DEFAULT_SPECS};
use shardwatch::detect::{run_all, FanOut, Hoarder, LargeTrade, Velocity};
use shardwatch::util::{alerts_by_player, top_n_by};
use shardwatch::{parse_line, Alert, Detector, Event, Severity};

fn events(text: &str) -> Vec<Event> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| parse_line(l).unwrap_or_else(|e| panic!("bad test line {l:?}: {e}")))
        .collect()
}

fn trade(tick: u64, from: &str, to: &str, gold: u64) -> String {
    format!("tick={tick} shard=0 seq={tick} TRADE id={tick} from={from} to={to} gold={gold}\n")
}

fn observe_all(d: &mut dyn Detector, evs: &[Event]) -> Vec<Alert> {
    let mut out: Vec<Alert> = evs.iter().flat_map(|e| d.observe(e)).collect();
    out.extend(d.finish());
    out
}

// ---------------------------------------------------------------- large_trade

#[test]
fn large_trade_severity_levels() {
    let evs = events(&[trade(1, "A", "B", 999), trade(2, "A", "B", 1000), trade(3, "C", "B", 2000)].concat());
    let mut d = LargeTrade { threshold: 1000 };
    assert_eq!(d.name(), "large_trade");
    let alerts = observe_all(&mut d, &evs);
    assert_eq!(alerts.len(), 2);
    assert_eq!((alerts[0].player.as_str(), alerts[0].tick, alerts[0].severity), ("A", 2, Severity::Medium));
    assert_eq!((alerts[1].player.as_str(), alerts[1].tick, alerts[1].severity), ("C", 3, Severity::High));
    assert!(alerts.iter().all(|a| a.detector == "large_trade" && !a.detail.is_empty()));
}

#[test]
fn large_trade_ignores_other_events() {
    let evs = events("tick=1 shard=0 seq=1 KILL player=A target=drake gold=99999");
    assert!(observe_all(&mut LargeTrade { threshold: 10 }, &evs).is_empty());
}

// ---------------------------------------------------------------- fan_out

#[test]
fn fan_out_needs_distinct_recipients() {
    // Same recipient over and over is not fan-out.
    let text: String = (1..=10).map(|t| trade(t, "M", "B", 10)).collect();
    let mut d = FanOut::new(3, 100);
    assert_eq!(d.name(), "fan_out");
    assert!(observe_all(&mut d, &events(&text)).is_empty());
}

#[test]
fn fan_out_alerts_once_per_burst() {
    let text = [
        trade(10, "M", "B1", 5),
        trade(11, "M", "B2", 5),
        trade(12, "X", "B9", 5), // other sender, irrelevant
        trade(13, "M", "B3", 5), // 3rd distinct recipient -> alert at 13
        trade(14, "M", "B4", 5), // history was cleared: no alert
        trade(15, "M", "B5", 5),
        trade(16, "M", "B6", 5), // 3 fresh recipients -> alert at 16
    ]
    .concat();
    let alerts = observe_all(&mut FanOut::new(3, 100), &events(&text));
    let got: Vec<(&str, u64, Severity)> = alerts.iter().map(|a| (a.player.as_str(), a.tick, a.severity)).collect();
    assert_eq!(got, [("M", 13, Severity::High), ("M", 16, Severity::High)]);
}

#[test]
fn fan_out_window_is_exclusive() {
    // window = 10: a trade 10 ticks ago is already forgotten.
    let text = [trade(0, "M", "B1", 5), trade(5, "M", "B2", 5), trade(10, "M", "B3", 5)].concat();
    assert!(observe_all(&mut FanOut::new(3, 10), &events(&text)).is_empty());
    let text = [trade(1, "M", "B1", 5), trade(5, "M", "B2", 5), trade(10, "M", "B3", 5)].concat();
    assert_eq!(observe_all(&mut FanOut::new(3, 10), &events(&text)).len(), 1);
}

// ---------------------------------------------------------------- velocity

#[test]
fn velocity_sums_received_gold_in_window() {
    let text = [
        trade(100, "A", "R", 1000),
        trade(150, "B", "R", 1000),
        trade(199, "C", "R", 1000), // sum 3000, not MORE than 3000
        trade(249, "D", "R", 1),    // 249-100 >= 100, so tick 100 is forgotten: 2001
        trade(260, "E", "R", 2000), // tick 150 is forgotten too: 1000+1+2000 = 3001 -> alert
        trade(261, "F", "R", 2999), // history cleared -> 2999, no alert
    ]
    .concat();
    let mut d = Velocity::new(3000, 100);
    assert_eq!(d.name(), "velocity");
    let alerts = observe_all(&mut d, &events(&text));
    let got: Vec<(&str, u64, Severity)> = alerts.iter().map(|a| (a.player.as_str(), a.tick, a.severity)).collect();
    assert_eq!(got, [("R", 260, Severity::Medium)]);
}

// ---------------------------------------------------------------- hoarder

#[test]
fn hoarder_reports_at_finish() {
    let text = [
        "tick=1 shard=0 seq=1 KILL player=Worker target=wolf gold=900\n".to_string(),
        trade(2, "Rich", "Worker", 1000), // Worker: received 1000, earned 900 -> not 2x
        trade(3, "Rich", "Mule", 600),
        trade(4, "Rich", "Mule", 600), // Mule: received 1200, earned 100 -> alert
        "tick=5 shard=0 seq=5 VENDOR_SELL player=Mule item=bread qty=1 gold=100\n".to_string(),
        "tick=9 shard=0 seq=9 CHAT player=Mule channel=world msg=\"hi\"\n".to_string(),
        trade(7, "Rich", "Ant", 1300), // Ant: received 1300, earned 0 -> alert
    ]
    .concat();
    let evs = events(&text);
    let mut d = Hoarder::new(1000);
    assert_eq!(d.name(), "hoarder");
    assert!(evs.iter().all(|e| d.observe(e).is_empty()), "hoarder only reports at finish");
    let alerts = d.finish();
    let got: Vec<(&str, u64, Severity)> = alerts.iter().map(|a| (a.player.as_str(), a.tick, a.severity)).collect();
    assert_eq!(got, [("Ant", 7, Severity::Low), ("Mule", 9, Severity::Low)]);
}

// ---------------------------------------------------------------- run_all

#[test]
fn run_all_combines_and_sorts() {
    let text = [trade(5, "Z", "A", 5000), trade(5, "B", "C", 5000), trade(6, "Q", "R", 1)].concat();
    let mut detectors: Vec<Box<dyn Detector>> =
        vec![Box::new(Velocity::new(100, 10)), Box::new(LargeTrade { threshold: 1000 }), Box::new(Hoarder::new(1))];
    let alerts = run_all(&events(&text), &mut detectors);
    let got: Vec<(u64, &str, &str)> = alerts.iter().map(|a| (a.tick, a.detector, a.player.as_str())).collect();
    // sorted by tick, then detector name (as a string), then player
    assert_eq!(
        got,
        [
            (5, "hoarder", "A"), // finish() alerts are sorted in too (tick = last seen)
            (5, "hoarder", "C"),
            (5, "large_trade", "B"),
            (5, "large_trade", "Z"),
            (5, "velocity", "A"),
            (5, "velocity", "C"),
            (6, "hoarder", "R"),
        ]
    );
}

// ---------------------------------------------------------------- config

#[test]
fn parses_every_detector() {
    let cases = [
        ("large_trade:threshold=2000", "large_trade"),
        ("fan_out:recipients=5,window=60", "fan_out"),
        ("  velocity : max_gain = 3000 , window = 500 ", "velocity"),
        ("hoarder:min_received=5000", "hoarder"),
    ];
    for (spec, name) in cases {
        let d = parse_detector(spec).unwrap_or_else(|e| panic!("{spec:?} should parse: {e}"));
        assert_eq!(d.name(), name);
    }
}

#[test]
fn parsed_detectors_use_their_parameters() {
    let mut d = parse_detector("large_trade:threshold=50").unwrap();
    let alerts = observe_all(d.as_mut(), &events(&trade(1, "A", "B", 100)));
    assert_eq!(alerts[0].severity, Severity::High);
}

#[test]
fn config_errors() {
    use ConfigError::*;
    let err = |s: &str| parse_detector(s).err().unwrap_or_else(|| panic!("{s:?} should fail"));
    assert_eq!(err(""), Malformed("".into()));
    assert!(matches!(err("fan_out:recipients"), Malformed(_)));
    assert_eq!(err("teleport_hack:x=1"), UnknownDetector("teleport_hack".into()));
    assert_eq!(err("large_trade"), MissingParam { detector: "large_trade".into(), param: "threshold".into() });
    assert_eq!(
        err("fan_out:recipients=5"),
        MissingParam { detector: "fan_out".into(), param: "window".into() }
    );
    assert_eq!(
        err("hoarder:min_received=5,color=red"),
        UnknownParam { detector: "hoarder".into(), param: "color".into() }
    );
    assert_eq!(err("velocity:max_gain=lots,window=5"), InvalidValue { param: "max_gain".into(), value: "lots".into() });
}

#[test]
fn config_error_messages() {
    let cases: [(ConfigError, &[&str]); 5] = [
        (ConfigError::Malformed("a:b".into()), &["a:b"]),
        (ConfigError::UnknownDetector("teleport".into()), &["teleport"]),
        (ConfigError::MissingParam { detector: "fan_out".into(), param: "window".into() }, &["fan_out", "window"]),
        (ConfigError::UnknownParam { detector: "hoarder".into(), param: "color".into() }, &["hoarder", "color"]),
        (ConfigError::InvalidValue { param: "max_gain".into(), value: "lots".into() }, &["max_gain", "lots"]),
    ];
    for (e, needles) in cases {
        let msg = e.to_string();
        for n in needles {
            assert!(msg.contains(n), "message {msg:?} should mention {n:?}");
        }
        let _as_dyn: Box<dyn std::error::Error> = Box::new(e);
    }
}

#[test]
fn default_detectors_match_specs() {
    let names: Vec<&str> = default_detectors().iter().map(|d| d.name()).collect();
    assert_eq!(names, ["large_trade", "fan_out", "velocity", "hoarder"]);
    assert_eq!(DEFAULT_SPECS.len(), 4);
}

// ---------------------------------------------------------------- util

#[test]
fn top_n_by_is_stable_and_borrowed() {
    let items = vec![("a", 3), ("b", 9), ("c", 3), ("d", 7), ("e", 3)];
    let top: Vec<&str> = top_n_by(&items, 4, |x| x.1).iter().map(|x| x.0).collect();
    assert_eq!(top, ["b", "d", "a", "c"]);
    assert!(top_n_by(&items, 0, |x| x.1).is_empty());
    assert_eq!(top_n_by(&items, 99, |x| x.1).len(), 5);
    assert!(std::ptr::eq(top_n_by(&items, 1, |x| x.1)[0], &items[1]));
    // works with any Ord key, e.g. a tuple or a String
    let by_name = top_n_by(&items, 2, |x| x.0.to_string());
    assert_eq!(by_name[0].0, "e");
}

#[test]
fn alerts_grouped_by_player() {
    let mk = |p: &str, t: u64| Alert {
        detector: "x",
        player: p.to_string(),
        tick: t,
        severity: Severity::Low,
        detail: "d".into(),
    };
    let alerts = vec![mk("B", 1), mk("A", 2), mk("B", 3)];
    let grouped = alerts_by_player(&alerts);
    let keys: Vec<&str> = grouped.keys().copied().collect();
    assert_eq!(keys, ["A", "B"]);
    let b_ticks: Vec<u64> = grouped["B"].iter().map(|a| a.tick).collect();
    assert_eq!(b_ticks, [1, 3]);
}

#[test]
fn severity_is_ordered() {
    assert!(Severity::Low < Severity::Medium && Severity::Medium < Severity::High);
}
