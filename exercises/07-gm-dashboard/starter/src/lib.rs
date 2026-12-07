//! Shardwatch, exercise 07: the GM dashboard (egui).
//!
//! - `model`:  JSON shapes from the exercise 06 API (given)
//! - `source`: load snapshots from a file or the API, on a background thread (your work)
//! - `state`:  all dashboard logic, no drawing, unit-tested (your work)
//! - `app`:    the egui UI (your work)

pub mod app;
pub mod model;
pub mod source;
pub mod state;
