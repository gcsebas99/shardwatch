//! Build detectors from short text specs, so the CLI (exercise 04) can configure them:
//!
//! ```text
//! large_trade:threshold=2000
//! fan_out:recipients=5,window=60
//! velocity:max_gain=3000,window=500
//! hoarder:min_received=5000
//! ```
//!
//! Format: `name:key=value,key=value`. Whitespace around the whole spec, names, keys
//! and values is ignored. Every parameter is required, unknown ones are errors, and all
//! values are unsigned integers.

use crate::detect::Detector;

/// The detector line-up used when the user doesn't pick their own.
pub const DEFAULT_SPECS: [&str; 4] = [
    "large_trade:threshold=2000",
    "fan_out:recipients=5,window=60",
    "velocity:max_gain=3000,window=500",
    "hoarder:min_received=5000",
];

/// Replace the `"todo"` messages with good ones (they're checked by the tests).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ConfigError {
    /// Empty spec, or a parameter without `=`.
    #[error("todo")]
    Malformed(String),
    #[error("todo")]
    UnknownDetector(String),
    #[error("todo")]
    MissingParam { detector: String, param: String },
    #[error("todo")]
    UnknownParam { detector: String, param: String },
    #[error("todo")]
    InvalidValue { param: String, value: String },
}

pub fn parse_detector(spec: &str) -> Result<Box<dyn Detector>, ConfigError> {
    let _ = spec;
    todo!()
}

/// All the detectors in `DEFAULT_SPECS`.
pub fn default_detectors() -> Vec<Box<dyn Detector>> {
    todo!()
}
