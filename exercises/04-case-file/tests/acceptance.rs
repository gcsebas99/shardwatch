//! Acceptance tests for exercise 04. Do not edit: these are the spec.
//! They run the compiled `shardwatch` binary like a user would.

use assert_cmd::Command;
use predicates::str::contains;
use serde_json::{json, Value};

fn fixture(name: &str) -> String {
    format!("{}/../tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"))
}

fn sw() -> Command {
    Command::cargo_bin("shardwatch").expect("binary builds")
}

fn json_out(args: &[&str]) -> Value {
    let out = sw().args(args).assert().success().get_output().stdout.clone();
    serde_json::from_slice(&out).unwrap_or_else(|e| {
        panic!("stdout is not valid JSON ({e}):\n{}", String::from_utf8_lossy(&out))
    })
}

// ---------------------------------------------------------------- summary

#[test]
fn summary_json() {
    let (a, b) = (fixture("shard-a.log"), fixture("shard-b.log"));
    let v = json_out(&["summary", &a, &b, "--format", "json"]);
    assert_eq!(v["lines"], 13);
    assert_eq!(v["events"], 12);
    assert_eq!(v["malformed"], 1);
    assert_eq!(v["first_tick"], 1);
    assert_eq!(v["last_tick"], 11);
    assert_eq!(v["players"], 3);
    assert_eq!(
        v["by_kind"],
        json!({"CHAT": 1, "HANDOFF": 1, "KILL": 1, "LOGIN": 3, "LOGOUT": 1, "TRADE": 4, "ZONE": 1})
    );
    let files = v["files"].as_array().expect("files is an array");
    assert_eq!(files.len(), 2);
    assert_eq!(files[0]["path"], a);
    assert_eq!(files[0]["lines"], 8);
    assert_eq!(files[0]["events"], 7);
    assert_eq!(files[0]["malformed"], 1);
    assert_eq!(files[1]["events"], 5);
}

#[test]
fn summary_text_is_the_default() {
    sw().args(["summary", &fixture("shard-a.log")])
        .assert()
        .success()
        .stdout(contains("events"))
        .stdout(contains("TRADE"));
}

#[test]
fn reads_stdin_when_given_a_dash() {
    let text = std::fs::read_to_string(fixture("shard-b.log")).unwrap();
    let out = sw()
        .args(["summary", "-", "--format", "json"])
        .write_stdin(text)
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let v: Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(v["events"], 5);
    assert_eq!(v["files"][0]["path"], "-");
}

// ---------------------------------------------------------------- player

#[test]
fn player_json_follows_the_player_across_shards() {
    let v = json_out(&["player", "Brimir", &fixture("shard-a.log"), &fixture("shard-b.log"), "--format", "json"]);
    assert_eq!(
        v,
        json!({
            "name": "Brimir",
            "gold": 2000,
            "online": true,
            "zone": null,
            "event_count": 6,
            "handoffs": 1,
            "starting_gold": 5000,
            "gold_earned": 0,
            "gold_spent": 0,
            "trades_sent": 2,
            "gold_sent": 3100,
            "trades_received": 1,
            "gold_received": 100,
            "top_partners": [
                {"name": "Calwyn", "trades": 2},
                {"name": "Orsa", "trades": 1}
            ]
        })
    );
}

#[test]
fn player_self_trades_do_not_count_as_trades() {
    let v = json_out(&["player", "Orsa", &fixture("shard-b.log"), "--format", "json"]);
    assert_eq!(v["gold"], 650);
    assert_eq!(v["online"], false);
    assert_eq!(v["trades_sent"], 0);
    assert_eq!(v["trades_received"], 1);
    assert_eq!(v["top_partners"], json!([{"name": "Brimir", "trades": 1}]));
}

#[test]
fn player_zone_is_reported() {
    let v = json_out(&["player", "Calwyn", &fixture("shard-a.log"), "--format", "json"]);
    assert_eq!(v["zone"], "gloomwood");
    assert_eq!(v["gold"], 2520);
    assert_eq!(v["starting_gold"], 100);
    assert_eq!(v["gold_earned"], 20);
}

#[test]
fn unknown_player_is_an_error() {
    sw().args(["player", "Nobody", &fixture("shard-a.log")])
        .assert()
        .code(1)
        .stderr(contains("Nobody"))
        .stderr(contains("not found"));
}

#[test]
fn player_text_output() {
    sw().args(["player", "Brimir", &fixture("shard-a.log")])
        .assert()
        .success()
        .stdout(contains("Brimir"));
}

// ---------------------------------------------------------------- alerts

#[test]
fn alerts_with_default_detectors() {
    let v = json_out(&["alerts", &fixture("shard-a.log"), &fixture("shard-b.log"), "--format", "json"]);
    let alerts = v.as_array().expect("an array of alerts");
    assert_eq!(alerts.len(), 1);
    assert_eq!(alerts[0]["detector"], "large_trade");
    assert_eq!(alerts[0]["player"], "Brimir");
    assert_eq!(alerts[0]["tick"], 3);
    assert_eq!(alerts[0]["severity"], "medium");
    assert!(alerts[0]["detail"].as_str().is_some_and(|d| !d.is_empty()));
}

#[test]
fn alerts_with_custom_detector_and_filters() {
    let (a, b) = (fixture("shard-a.log"), fixture("shard-b.log"));
    let base = ["alerts", a.as_str(), b.as_str(), "--detector", "large_trade:threshold=100", "--format", "json"];

    let all = json_out(&base);
    let got: Vec<(String, u64, String)> = all
        .as_array()
        .unwrap()
        .iter()
        .map(|a| (a["player"].as_str().unwrap().to_string(), a["tick"].as_u64().unwrap(), a["severity"].as_str().unwrap().to_string()))
        .collect();
    assert_eq!(
        got,
        [("Brimir".to_string(), 3, "high".to_string()), ("Calwyn".into(), 6, "medium".into()), ("Brimir".into(), 10, "high".into())]
    );

    let high = json_out(&[&base[..], &["--min-severity", "high"]].concat());
    assert_eq!(high.as_array().unwrap().len(), 2);

    let calwyn = json_out(&[&base[..], &["--player", "Calwyn"]].concat());
    assert_eq!(calwyn.as_array().unwrap().len(), 1);
}

#[test]
fn several_detectors_can_be_combined() {
    let v = json_out(&[
        "alerts",
        &fixture("shard-a.log"),
        "--detector",
        "large_trade:threshold=100",
        "--detector",
        "velocity:max_gain=1000,window=10",
        "--format",
        "json",
    ]);
    let detectors: Vec<&str> = v.as_array().unwrap().iter().map(|a| a["detector"].as_str().unwrap()).collect();
    assert!(detectors.contains(&"large_trade") && detectors.contains(&"velocity"), "{detectors:?}");
}

#[test]
fn bad_detector_spec_is_a_usage_error() {
    sw().args(["alerts", &fixture("shard-a.log"), "--detector", "teleport_hack:x=1"])
        .assert()
        .code(2)
        .stderr(contains("teleport_hack"));
}

// ---------------------------------------------------------------- errors & usage

#[test]
fn missing_file_is_a_clean_error() {
    sw().args(["summary", "/definitely/not/here.log"])
        .assert()
        .code(1)
        .stderr(contains("/definitely/not/here.log"));
}

#[test]
fn no_files_is_a_usage_error() {
    sw().args(["summary"]).assert().code(2);
}

#[test]
fn unknown_format_is_a_usage_error() {
    sw().args(["summary", &fixture("shard-a.log"), "--format", "yaml"]).assert().code(2);
}

#[test]
fn help_lists_the_subcommands() {
    sw().arg("--help")
        .assert()
        .success()
        .stdout(contains("summary"))
        .stdout(contains("player"))
        .stdout(contains("alerts"));
}

#[test]
fn handles_the_real_data() {
    let data = format!("{}/../../../data/shards", env!("CARGO_MANIFEST_DIR"));
    let files: Vec<String> = (0..12).map(|s| format!("{data}/shard-{s:02}.log")).collect();
    let mut args = vec!["summary".to_string()];
    args.extend(files);
    args.extend(["--format".into(), "json".into()]);
    let out = sw().args(&args).assert().success().get_output().stdout.clone();
    let v: Value = serde_json::from_slice(&out).unwrap();
    assert!(v["events"].as_u64().unwrap() > 20_000);
}
