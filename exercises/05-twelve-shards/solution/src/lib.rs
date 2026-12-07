//! Shardwatch, exercise 05: twelve shards at once.
//!
//! - `events`, `ledger`: known-good from earlier exercises
//! - `ingest`:   read many files in parallel, merge them into one timeline (your work)
//! - `pipeline`: a producer/consumer pipeline with channels and shared state (your work)
//! - `stats`:    data parallelism with rayon (your work)
//! - `audit`:    the global ledger replay that cracks the case (your work)

pub mod audit;
pub mod events;
pub mod ingest;
pub mod ledger;
pub mod pipeline;
pub mod stats;

pub use events::{Event, EventKind, ParseError, Summary, parse_line, summarize};
