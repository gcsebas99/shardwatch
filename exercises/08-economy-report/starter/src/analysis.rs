//! The economy analysis in pure Rust. No Python types in this file: `lib.rs` converts.

use std::collections::HashMap;
use std::io;
use std::path::PathBuf;

use crate::audit::Mismatch;

/// Everything `economy_report.analyze` computes (see its docstring for exact semantics).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Analysis {
    pub events: usize,
    pub malformed: usize,
    /// KILL + VENDOR_SELL gold per player.
    pub earned: HashMap<String, u64>,
    /// `(bucket_start_tick, total_gold_after_bucket)` for every bucket with events.
    pub supply: Vec<(u64, u64)>,
    pub mismatches: Vec<Mismatch>,
}

/// TODO: parse every file **in parallel with rayon** (`ingest::parse_file` is given),
/// merge into one timeline (`ingest::merge_streams`), then compute everything in
/// `Analysis` in a single pass over the merged events if you can: one `Ledger` for the
/// supply, and `audit::find_handoff_mismatches` for the mismatches (or fold its logic in).
///
/// `bucket` is > 0 (lib.rs validates it).
pub fn analyze(paths: &[PathBuf], bucket: u64) -> io::Result<Analysis> {
    let _ = (paths, bucket);
    todo!()
}
