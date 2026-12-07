//! Where snapshots come from, and loading them without freezing the UI.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};

use crate::model::Snapshot;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// A snapshot JSON file on disk (offline mode).
    File(PathBuf),
    /// The base URL of a running exercise 06 API, e.g. `http://localhost:8080`.
    Http(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SourceMessage {
    Loading,
    Loaded(Snapshot),
    Failed(String),
}

/// TODO: read and deserialize a snapshot JSON file. Errors should say which file and why.
pub fn load_snapshot_file(path: &Path) -> anyhow::Result<Snapshot> {
    let _ = path;
    todo!()
}

/// TODO: build a `Snapshot` from a running exercise 06 API with blocking `reqwest`:
/// `GET {base}/players?limit=500`, `/alerts`, `/mismatches`, `/economy/supply`.
/// Tolerate a trailing `/` in `base_url`. Use a timeout. Treat non-2xx statuses as errors.
pub fn fetch_snapshot(base_url: &str) -> anyhow::Result<Snapshot> {
    let _ = base_url;
    todo!()
}

pub fn load(source: &Source) -> anyhow::Result<Snapshot> {
    match source {
        Source::File(path) => load_snapshot_file(path),
        Source::Http(url) => fetch_snapshot(url),
    }
}

/// TODO: load `source` on a background thread so the UI never blocks.
/// The receiver gets `Loading`, then exactly one of `Loaded` / `Failed` (with the full
/// error chain as text). Call `on_message()` after each send. The app passes a closure
/// that calls `ctx.request_repaint()`, so egui wakes up to show the news.
pub fn spawn_loader(source: Source, on_message: impl Fn() + Send + 'static) -> Receiver<SourceMessage> {
    let _ = (source, on_message, mpsc::channel::<SourceMessage>);
    todo!()
}
