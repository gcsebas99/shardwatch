//! Reading many shard files and merging them into one global timeline.

use std::io;
use std::path::{Path, PathBuf};

use crate::events::{Event, parse_line};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedFile {
    pub path: PathBuf,
    pub lines: usize,
    pub malformed: usize,
    /// In file order (which is `(tick, seq)` order for a real shard log).
    pub events: Vec<Event>,
}

/// Given: parse one file.
pub fn parse_file(path: &Path) -> io::Result<ParsedFile> {
    let text = std::fs::read_to_string(path)?;
    let mut parsed = ParsedFile { path: path.to_path_buf(), lines: 0, malformed: 0, events: Vec::new() };
    for line in text.lines() {
        parsed.lines += 1;
        match parse_line(line) {
            Ok(event) => parsed.events.push(event),
            Err(_) => parsed.malformed += 1,
        }
    }
    Ok(parsed)
}

/// Given: the baseline. One file after another.
pub fn parse_files_sequential(paths: &[PathBuf]) -> io::Result<Vec<ParsedFile>> {
    paths.iter().map(|p| parse_file(p)).collect()
}

/// TODO: same result as `parse_files_sequential` (same order!), but each file is parsed
/// on its own thread. Use `std::thread::scope` so threads can borrow `paths`.
/// If any file fails, return one of the errors. Never panic because a file is missing.
pub fn parse_files_parallel(paths: &[PathBuf]) -> io::Result<Vec<ParsedFile>> {
    let _ = paths;
    todo!()
}

/// TODO: merge per-shard event streams into one stream ordered by `(tick, shard, seq)`.
///
/// Each input stream is already sorted by `(tick, shard, seq)` (true for a single shard
/// log). Do a k-way merge with `std::collections::BinaryHeap` instead of concatenating
/// and sorting: O(n log k) instead of O(n log n), and it would work on streams that don't
/// fit in memory. Events must be moved, not cloned.
pub fn merge_streams(streams: Vec<Vec<Event>>) -> Vec<Event> {
    let _ = streams;
    todo!()
}
