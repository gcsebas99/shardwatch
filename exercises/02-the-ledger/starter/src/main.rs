//! `cargo run --release -- <shard-log>`: replay one shard into a ledger and report on it.

fn main() {
    // TODO:
    // - parse the file with shardwatch::parse_line, apply every event to a Ledger
    // - count (don't crash on) ledger errors; print the first few
    // - print: number of players, total gold, the 10 richest players, who's online,
    //   and the 10 busiest players using view::busiest_players
    todo!()
}
