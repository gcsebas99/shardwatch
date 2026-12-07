//! `cargo run -- <path-to-shard-log>` prints a summary of one shard log.
//!
//! Example: cargo run -- ../../../data/shards/shard-04.log

fn main() {
    // TODO:
    // 1. read the first CLI argument (std::env::args), print a usage message and exit
    //    with code 2 if it's missing
    // 2. read the file to a String (std::fs::read_to_string); on error print it to
    //    stderr and exit with code 1
    // 3. call shardwatch::summarize and print the result in a readable way, e.g.
    //
    //    shard-04.log: 2611 lines, 2600 events, 11 malformed, ticks 0..19998
    //      KILL          612
    //      TRADE         233
    //      ...
    todo!()
}
