//! The server binary.
//!
//! TODO:
//! - read config from environment variables, with defaults:
//!     SHARDWATCH_DATA_DIR (default "../../../data/shards")
//!     DATABASE_URL        (default "sqlite://cases.db?mode=rwc")
//!     PORT                (default 8080), bind 0.0.0.0
//! - initialise `tracing_subscriber` (respect RUST_LOG, default "info")
//! - `build_app`, add a `tower_http::trace::TraceLayer`, serve with `axum::serve`
//! - graceful shutdown on Ctrl+C / SIGTERM (`with_graceful_shutdown`). Docker sends SIGTERM
//! - on startup errors print them and exit non-zero (`fn main() -> anyhow::Result<()>` is fine)

fn main() {
    todo!()
}
