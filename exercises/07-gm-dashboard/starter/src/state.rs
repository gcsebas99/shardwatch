//! All dashboard logic that isn't drawing. Pure, synchronous, unit-testable.

use crate::model::{AlertRow, MismatchRow, PlayerRow, Snapshot};
use crate::source::SourceMessage;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Status {
    #[default]
    Idle,
    Loading,
    Ready,
    Error(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SortBy {
    #[default]
    Gold,
    Name,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Filters {
    pub search: String,
    pub online_only: bool,
    pub min_gold: u64,
    pub sort: SortBy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stats {
    pub players: usize,
    pub online: usize,
    pub total_gold: u64,
    pub duped_gold: i64,
}

#[derive(Debug, Default)]
pub struct DashboardState {
    pub snapshot: Option<Snapshot>,
    pub filters: Filters,
    pub selected: Option<String>,
    pub status: Status,
}

impl DashboardState {
    pub fn new() -> Self {
        Self::default()
    }

    /// TODO: apply a loader message.
    /// - `Loading`: status `Loading`, keep showing the old snapshot (no flicker)
    /// - `Loaded`: replace the snapshot, status `Ready`; if the selected player no longer
    ///   exists, clear the selection
    /// - `Failed(e)`: status `Error(e)`, keep the old snapshot
    pub fn handle(&mut self, msg: SourceMessage) {
        let _ = msg;
        todo!()
    }

    /// TODO: players after filters, in sort order. Empty without a snapshot.
    /// - `search`: case-insensitive substring of the name (whitespace-trimmed; empty = all)
    /// - `online_only`, `min_gold` (inclusive)
    /// - `SortBy::Gold`: gold descending, ties by name ascending · `SortBy::Name`: ascending
    pub fn visible_players(&self) -> Vec<&PlayerRow> {
        todo!()
    }

    /// TODO: select a player by exact name. Returns false (and changes nothing) if they don't exist.
    pub fn select(&mut self, name: &str) -> bool {
        let _ = name;
        todo!()
    }

    /// TODO
    pub fn selected_player(&self) -> Option<&PlayerRow> {
        todo!()
    }

    /// TODO: the selected player's alerts, in snapshot order (empty if nothing selected).
    pub fn alerts_for_selected(&self) -> Vec<&AlertRow> {
        todo!()
    }

    /// TODO: same for handoff mismatches.
    pub fn mismatches_for_selected(&self) -> Vec<&MismatchRow> {
        todo!()
    }

    /// TODO: the supply series as `[tick, total_gold]` pairs for `egui_plot`.
    pub fn supply_points(&self) -> Vec<[f64; 2]> {
        todo!()
    }

    /// TODO: the `n` biggest *increases* between consecutive supply points, as
    /// `(tick of the later point, increase)`, biggest first, ties by tick ascending.
    pub fn biggest_jumps(&self, n: usize) -> Vec<(u64, i64)> {
        let _ = n;
        todo!()
    }

    /// TODO: headline numbers. `None` without a snapshot.
    /// `duped_gold` is the sum of `duped` over all mismatches.
    pub fn stats(&self) -> Option<Stats> {
        todo!()
    }
}
