//! The HTTP API. See the exercise README for the full endpoint contract.

use std::path::PathBuf;

use axum::Router;

/// Everything `build_app` needs. `main.rs` fills this from environment variables;
/// the tests fill it directly.
#[derive(Debug, Clone)]
pub struct Config {
    /// Directory containing the `shard-*.log` files.
    pub data_dir: PathBuf,
    /// sqlx SQLite URL, e.g. `sqlite://cases.db?mode=rwc` or `sqlite::memory:`.
    pub database_url: String,
}

/// Load the world, connect to the database (creating tables if needed) and return the
/// fully wired router with its state.
///
/// TODO: implement. Suggested pieces:
/// - `struct AppState { world: Arc<World>, db: SqlitePool }` (derive `Clone`)
/// - one handler function per endpoint, using extractors: `State`, `Path`, `Query`, `Json`
/// - `enum ApiError` implementing `IntoResponse` -> `{"error": "..."}` with the right status
/// - `World::load` is blocking (parallel file parsing); run it with `tokio::task::spawn_blocking`
pub async fn build_app(config: Config) -> anyhow::Result<Router> {
    let _ = config;
    todo!()
}
