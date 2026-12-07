//! `cargo run --release -- ../../../data/shards/*.log`
//!
//! Run the default detectors over every shard and print the most-alerted players.

fn main() {
    // TODO:
    // 1. parse every file given on the command line (skip malformed lines)
    // 2. put all events in one Vec and sort by (tick, shard, seq). Detectors expect time order
    // 3. run_all with config::default_detectors()
    // 4. print alert counts per detector, then the 10 players with the most alerts
    //    (util::alerts_by_player + util::top_n_by), with their alerts' severities
    todo!()
}
