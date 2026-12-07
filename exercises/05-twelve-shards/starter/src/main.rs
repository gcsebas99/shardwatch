//! `cargo run --release -- ../../../data/shards`
//!
//! TODO: crack the case.
//! 1. list the `.log` files in the directory given as the first argument (sorted)
//! 2. `parse_files_parallel`, then `merge_streams` the event vectors
//! 3. `find_handoff_mismatches` on the merged timeline
//! 4. print every mismatch, then a per-player total of duped gold, biggest first
//! 5. check your answer: python3 ../../../tools/check_answer.py <player> <gold>

fn main() {
    todo!()
}
