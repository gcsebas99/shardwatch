//! `cargo run -- <path-to-shard-log>` prints a summary of one shard log.
//!
//! Example: cargo run -- ../../../data/shards/shard-04.log

use shardwatch::summarize;
use std::{env, fs, process};

fn main() {
    // TODO:
    // 1. read the first CLI argument (std::env::args), print a usage message and exit
    //    with code 2 if it's missing
    let args: Vec<String> = env::args().collect();

    let first_arg = args.get(1);

    println!("--- Shardwatch LOGS Analyzer ---");

    match first_arg {
        Some(value) => println!("Analyzing log: {}", value),
        None => {
            eprintln!("No log file path provided");
            process::exit(2);
        }
    }

    let Some(path) = first_arg else { return };

    // 2. read the file to a String (std::fs::read_to_string); on error print it to
    //    stderr and exit with code 1

    let contents = fs::read_to_string(path).unwrap_or_else(|err| {
        eprintln!("Failed to read '{}': {}", path, err);
        process::exit(1);
    });

    // 3. call shardwatch::summarize and print the result in a readable way, e.g.
    //
    //    shard-04.log: 2611 lines, 2600 events, 11 malformed, ticks 0..19998
    //      KILL          612
    //      TRADE         233
    //      ...
    let summary = summarize(&contents);

    println!("{:#?}", summary);
}
