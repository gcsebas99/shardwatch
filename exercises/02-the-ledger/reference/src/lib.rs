//! Shardwatch, exercise 02: the world ledger.
//!
//! - `events`: the parser from exercise 01 (given, known-good)
//! - `ledger`: an in-memory model of every player's state (your work)
//! - `view`:   zero-copy, borrowed views over raw log text (your work)

pub mod events;
pub mod ledger;
pub mod view;

pub use events::{Event, EventKind, ParseError, parse_line};
