//! Shardwatch, exercise 03: pluggable fraud detectors.
//!
//! - `events`: the parser (given, known-good)
//! - `detect`: the `Detector` trait and four detectors (your work)
//! - `config`: build detectors from text specs like `"fan_out:recipients=5,window=60"` (your work)
//! - `util`:   small generic helpers (your work)

pub mod config;
pub mod detect;
pub mod events;
pub mod util;

pub use detect::{Alert, Detector, Severity};
pub use events::{Event, EventKind, ParseError, parse_line};
