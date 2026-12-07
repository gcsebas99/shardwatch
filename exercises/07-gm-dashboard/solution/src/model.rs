//! Data the dashboard shows: the JSON shapes served by the exercise 06 API.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerRow {
    pub name: String,
    pub gold: u64,
    pub zone: Option<String>,
    pub online: bool,
    pub event_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AlertRow {
    pub detector: String,
    pub player: String,
    pub tick: u64,
    pub severity: String,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MismatchRow {
    pub player: String,
    pub tick: u64,
    pub shard: u8,
    pub from_shard: u8,
    pub snapshot_tick: u64,
    pub carried: u64,
    pub expected: u64,
    pub duped: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SupplyPoint {
    pub tick: u64,
    pub total_gold: u64,
}

/// Everything the dashboard needs, fetched in one go.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Snapshot {
    pub players: Vec<PlayerRow>,
    pub alerts: Vec<AlertRow>,
    pub mismatches: Vec<MismatchRow>,
    pub supply: Vec<SupplyPoint>,
}
