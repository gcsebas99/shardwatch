//! Shardwatch, exercise 01: turn raw Aethermoor log lines into typed events.
//!
//! The types below are the contract the acceptance tests use. Implement every
//! `todo!()`. You may add private helpers, modules and your own unit tests freely.

use std::collections::BTreeMap;
use std::fmt;

/// One parsed log line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub tick: u64,
    pub shard: u8,
    pub seq: u64,
    pub kind: EventKind,
}

/// Everything that can happen in Aethermoor (see docs/LOG_FORMAT.md).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventKind {
    Login { player: String, gold: u64 },
    Logout { player: String },
    Zone { player: String, from: String, to: String },
    Kill { player: String, target: String, gold: u64 },
    Loot { player: String, item: String, qty: u32 },
    VendorSell { player: String, item: String, qty: u32, gold: u64 },
    VendorBuy { player: String, item: String, qty: u32, gold: u64 },
    Craft { player: String, item: String, cost: u64 },
    Trade { id: u64, from: String, to: String, gold: u64 },
    Handoff { player: String, from_shard: u8, snapshot_tick: u64, gold: u64 },
    Chat { player: String, channel: String, msg: String },
}

impl EventKind {
    /// The kind as written in the log, e.g. `"VENDOR_SELL"`.
    pub fn name(&self) -> &'static str {
        todo!()
    }
}

/// Why a line could not be parsed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    /// The line is empty or only whitespace.
    Empty,
    /// A required header or body field is absent. Holds the field name, e.g. `"player"`.
    /// The header (`tick`, `shard`, `seq`) must be the first three tokens, in order;
    /// if the first token isn't `tick=...` that's `MissingField("tick")`, and so on.
    MissingField(&'static str),
    /// A field that should be a number isn't one (or doesn't fit its type).
    InvalidNumber { field: &'static str, value: String },
    /// The header is fine but there is no event kind after it.
    MissingKind,
    /// The kind token isn't one we know, e.g. `"TRAED"`.
    UnknownKind(String),
    /// A body token without `=` in it.
    BadToken(String),
    /// A quoted value (`msg="...`) never closes.
    UnterminatedQuote,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Human-readable messages. Mention the field / token involved.
        let _ = f;
        todo!()
    }
}

impl std::error::Error for ParseError {}

/// Parse a single log line.
pub fn parse_line(line: &str) -> Result<Event, ParseError> {
    let _ = line;
    todo!()
}

/// Statistics for a whole log file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Summary {
    /// Number of lines in the input (as counted by `str::lines`).
    pub lines: usize,
    /// Lines that parsed successfully.
    pub events: usize,
    /// Lines that failed to parse (including empty lines).
    pub malformed: usize,
    /// Successfully parsed events per kind name (`"TRADE"` -> 412, ...).
    pub by_kind: BTreeMap<&'static str, usize>,
    /// Smallest and largest tick among successfully parsed events.
    pub first_tick: Option<u64>,
    pub last_tick: Option<u64>,
}

/// Parse every line of `input` and collect statistics. Never panics on bad lines.
pub fn summarize(input: &str) -> Summary {
    let _ = input;
    todo!()
}
