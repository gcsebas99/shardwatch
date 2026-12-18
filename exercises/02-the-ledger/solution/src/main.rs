//! `cargo run --release -- <shard-log>`: replay one shard into a ledger and report on it.

use shardwatch::{
    ledger::{Ledger, LedgerError},
    view::busiest_players,
};
use std::{env, fs, process};

const PRINTABLE_LEDGER_ERRORS: usize = 8;

fn main() {
    // TODO:
    // - parse the file with shardwatch::parse_line, apply every event to a Ledger
    // - count (don't crash on) ledger errors; print the first few
    // - print: number of players, total gold, the 10 richest players, who's online,
    //   and the 10 busiest players using view::busiest_players

    // 1. read log file
    let args: Vec<String> = env::args().collect();
    let first_arg = args.get(1);
    println!("--- Shardwatch Ledger Processing ---");
    match first_arg {
        Some(value) => println!("Processing log: {}", value),
        None => {
            eprintln!("No log file path provided");
            process::exit(2);
        }
    }
    let Some(path) = first_arg else { return };
    let contents = fs::read_to_string(path).unwrap_or_else(|err| {
        eprintln!("Failed to read '{}': {}", path, err);
        process::exit(1);
    });

    // 2. Create ledger
    let mut ledger = Ledger::new();

    // 3. Apply events into ledger
    let total_lines = contents.lines().count();
    let mut parse_errors = 0;
    let mut ledger_error_unknown = 0;
    let mut ledger_error_insufficient = 0;
    let mut ledger_error_gold_overflow = 0;
    let mut errors: Vec<LedgerError> = Vec::with_capacity(PRINTABLE_LEDGER_ERRORS);
    for line in contents.lines() {
        let Ok(event) = shardwatch::parse_line(line) else {
            parse_errors += 1;
            continue;
        };
        match ledger.apply(&event) {
            Ok(applied) => applied,
            Err(e) => {
                match &e {
                    LedgerError::UnknownPlayer { .. } => ledger_error_unknown += 1,
                    LedgerError::InsufficientGold { .. } => ledger_error_insufficient += 1,
                    LedgerError::GoldOverflow { .. } => ledger_error_gold_overflow += 1,
                };
                if errors.len() < PRINTABLE_LEDGER_ERRORS {
                    errors.push(e);
                }
                continue;
            }
        }
    }

    // 4. Show parsing results
    let events_count = total_lines - parse_errors;
    let events_applied = events_count
        - (ledger_error_unknown + ledger_error_insufficient + ledger_error_gold_overflow);
    println!("--> Parsing results:");
    println!("Total lines in log: {}", total_lines);
    println!("Failed lines while parsing: {}", parse_errors);
    println!("Events parsed: {}", events_count);
    println!("Events applied: {}", events_applied);
    println!("Unknown player erros: {}", ledger_error_unknown);
    println!("Insufficient funds erros: {}", ledger_error_insufficient);
    println!("Gold overflow erros: {}", ledger_error_gold_overflow);
    println!("--Errors sample--");
    for err in errors {
        println!("{}", err);
    }
    println!("-------");

    // 5. Show ledger results
    let richest_players = ledger.richest(10);
    println!("--> Ledger status:");
    println!("Number of players: {}", ledger.len());
    println!("Total gold: {}", ledger.total_gold());
    println!("--Richest players--");
    for r_player in richest_players {
        println!("{} ... G {}", r_player.name, r_player.gold);
    }
    println!("-------");
    println!("Online players: {}", ledger.online_players().join(", "));

    // 6. Busiest players
    let busiest_players = busiest_players(&contents, 10);
    println!("--Busiest players--");
    for b_player in busiest_players {
        println!("{} ... events: {}", b_player.0, b_player.1);
    }
    println!("-------");
}
