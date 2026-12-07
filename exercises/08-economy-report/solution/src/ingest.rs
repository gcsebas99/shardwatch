//! Known-good from exercise 05.

use std::cmp::Reverse;
use std::collections::BinaryHeap;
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

/// same result as `parse_files_sequential` (same order!), but each file is parsed
/// on its own thread. Use `std::thread::scope` so threads can borrow `paths`.
/// If any file fails, return one of the errors. Never panic because a file is missing.
pub fn parse_files_parallel(paths: &[PathBuf]) -> io::Result<Vec<ParsedFile>> {
    std::thread::scope(|s| {
        let handles: Vec<_> = paths.iter().map(|p| s.spawn(move || parse_file(p))).collect();
        handles
            .into_iter()
            .map(|h| h.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic)))
            .collect()
    })
}

/// merge per-shard event streams into one stream ordered by `(tick, shard, seq)`.
///
/// Each input stream is already sorted by `(tick, shard, seq)` (true for a single shard
/// log). Do a k-way merge with `std::collections::BinaryHeap` instead of concatenating
/// and sorting: O(n log k) instead of O(n log n), and it would work on streams that don't
/// fit in memory. Events must be moved, not cloned.
pub fn merge_streams(streams: Vec<Vec<Event>>) -> Vec<Event> {
    let total = streams.iter().map(Vec::len).sum();
    let mut iters: Vec<std::vec::IntoIter<Event>> = streams.into_iter().map(Vec::into_iter).collect();
    let mut heap = BinaryHeap::with_capacity(iters.len());
    for (i, it) in iters.iter_mut().enumerate() {
        if let Some(e) = it.next() {
            heap.push(Reverse(Head { key: (e.tick, e.shard, e.seq), stream: i, event: e }));
        }
    }
    let mut out = Vec::with_capacity(total);
    while let Some(Reverse(head)) = heap.pop() {
        if let Some(e) = iters[head.stream].next() {
            heap.push(Reverse(Head { key: (e.tick, e.shard, e.seq), stream: head.stream, event: e }));
        }
        out.push(head.event);
    }
    out
}

struct Head {
    key: (u64, u8, u64),
    stream: usize,
    event: Event,
}

impl PartialEq for Head {
    fn eq(&self, other: &Self) -> bool {
        (self.key, self.stream) == (other.key, other.stream)
    }
}
impl Eq for Head {}
impl PartialOrd for Head {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Head {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        (self.key, self.stream).cmp(&(other.key, other.stream))
    }
}
