//! `cargo run --release -- <shard-log>`: replay one shard into a ledger and report on it.

use std::process::ExitCode;
use std::{env, fs};

use shardwatch::ledger::Ledger;
use shardwatch::parse_line;
use shardwatch::view::busiest_players;

const SHOWN_ERRORS: usize = 5;
const TOP: usize = 10;

fn main() -> ExitCode {
    let Some(path) = env::args().nth(1) else {
        eprintln!("usage: shardwatch <path-to-shard-log>");
        return ExitCode::from(2);
    };
    let input = match fs::read_to_string(&path) {
        Ok(input) => input,
        Err(err) => {
            eprintln!("error: cannot read {path}: {err}");
            return ExitCode::FAILURE;
        }
    };

    let mut ledger = Ledger::new();
    let (mut malformed, mut rejected) = (0, 0);
    for line in input.lines() {
        let Ok(event) = parse_line(line) else {
            malformed += 1;
            continue;
        };
        if let Err(err) = ledger.apply(&event) {
            rejected += 1;
            if rejected <= SHOWN_ERRORS {
                eprintln!("  rejected: {err}");
            }
        }
    }

    println!("{path}");
    println!("  {malformed} malformed lines, {rejected} rejected events");
    println!(
        "  {} players, {} gold in total",
        ledger.len(),
        ledger.total_gold()
    );

    println!("\nRichest");
    for p in ledger.richest(TOP) {
        println!("  {:<14} {:>8}", p.name, p.gold);
    }

    let online = ledger.online_players();
    println!("\nOnline ({})", online.len());
    println!("  {}", online.join(", "));

    println!("\nBusiest");
    for (name, count) in busiest_players(&input, TOP) {
        println!("  {name:<14} {count:>8}");
    }
    ExitCode::SUCCESS
}
