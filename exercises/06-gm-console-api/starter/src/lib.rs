//! Shardwatch, exercise 06: the GM console backend.
//!
//! Known-good modules from earlier exercises: `events`, `ledger`, `detect`, `config`,
//! `util`, `ingest`, `audit`, plus `world` (loads and analyses a data directory once).
//!
//! Your work: `app` (router, handlers, errors, state), `db` (cases in SQLite) and
//! `main.rs` (config from env, logging, graceful shutdown), plus a Dockerfile.

pub mod app;
pub mod audit;
pub mod config;
pub mod db;
pub mod detect;
pub mod events;
pub mod ingest;
pub mod ledger;
pub mod util;
pub mod world;

pub use app::{Config, build_app};
