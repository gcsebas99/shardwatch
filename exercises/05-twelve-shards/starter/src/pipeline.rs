//! A producer/consumer pipeline: readers -> bounded channel -> worker pool.
//!
//! ```text
//!  reader thread (file 1) ─┐                          ┌─ worker 1 ─┐
//!  reader thread (file 2) ─┼─> sync_channel(batches) ─┼─ worker 2 ─┼─> shared counters
//!  ...                     ─┘                          └─ worker N ─┘
//! ```

use std::collections::BTreeMap;
use std::io;
use std::path::PathBuf;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PipelineReport {
    pub lines: usize,
    pub events: usize,
    pub malformed: usize,
    pub by_kind: BTreeMap<&'static str, usize>,
}

/// TODO: count lines/events/malformed/by_kind over all files using this design:
///
/// - **one reader thread per file** reads it and sends `Vec<String>` batches of up to
///   `batch_size` lines through a **bounded** `std::sync::mpsc::sync_channel` (capacity
///   of a few batches, so readers can't run far ahead of workers: back-pressure)
/// - **`workers` worker threads** (treat 0 as 1) share the single `Receiver` (hint: it is
///   not `Clone`; wrap it) and parse lines with `parse_line`
/// - the `malformed` count lives in an `AtomicUsize`; the per-kind counts live in an
///   `Arc<Mutex<BTreeMap<..>>>`. Keep each worker's critical section short: count
///   locally per batch, then lock once to merge
/// - if a reader fails (missing file...), return that `io::Error` after shutting the
///   pipeline down cleanly. No panics, no hanging threads
///
/// The result must equal `summarize` run over every file.
pub fn run_pipeline(paths: &[PathBuf], workers: usize, batch_size: usize) -> io::Result<PipelineReport> {
    let _ = (paths, workers, batch_size);
    todo!()
}
