//! Shardwatch, exercise 04: the investigation CLI.
//!
//! Everything in this library is known-good code from exercises 01–03. Your work is the
//! binary: `src/main.rs` and whatever modules you add next to it (`cli.rs`, `report.rs`,
//! `input.rs`...).

pub mod config;
pub mod detect;
pub mod events;
pub mod ledger;
pub mod util;

pub use detect::{Alert, Detector, Severity};
pub use events::{Event, EventKind, ParseError, parse_line};
pub use ledger::{Ledger, LedgerError, Player};
