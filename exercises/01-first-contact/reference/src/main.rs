//! `cargo run -- <path-to-shard-log>` prints a summary of one shard log.
//!
//! Example: cargo run -- ../../../data/shards/shard-04.log

use std::path::Path;
use std::process::ExitCode;
use std::{env, fs};

use shardwatch::summarize;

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

    let s = summarize(&input);
    let file_name = Path::new(&path)
        .file_name()
        .map_or(path.as_str().into(), |name| name.to_string_lossy());
    let ticks = match (s.first_tick, s.last_tick) {
        (Some(first), Some(last)) => format!("ticks {first}..{last}"),
        _ => "no ticks".to_string(),
    };

    println!(
        "{file_name}: {} lines, {} events, {} malformed, {ticks}",
        s.lines, s.events, s.malformed
    );
    for (kind, count) in &s.by_kind {
        println!("  {kind:<12} {count:>6}");
    }
    ExitCode::SUCCESS
}
