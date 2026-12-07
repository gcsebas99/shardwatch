//! Known-good: everything the API serves, computed once at startup.
//!
//! The world is immutable after loading, so it can be shared between request handlers
//! with a plain `Arc<World>`, no locks needed.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use crate::audit::{Mismatch, find_handoff_mismatches};
use crate::config::default_detectors;
use crate::detect::{Alert, run_all};
use crate::ingest::{merge_streams, parse_files_parallel};
use crate::ledger::Ledger;

/// Width of one point of the gold-supply series, in ticks.
pub const SUPPLY_BUCKET: u64 = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub struct SupplyPoint {
    /// First tick of the bucket.
    pub tick: u64,
    /// Total gold held by all players after the last event of the bucket.
    pub total_gold: u64,
}

#[derive(Debug)]
pub struct World {
    pub ledger: Ledger,
    pub event_count: usize,
    pub alerts: Vec<Alert>,
    pub mismatches: Vec<Mismatch>,
    pub supply: Vec<SupplyPoint>,
}

impl World {
    /// Load every `*.log` file in `dir` and replay them as one world.
    pub fn load(dir: &Path) -> Result<World> {
        let mut paths: Vec<PathBuf> = std::fs::read_dir(dir)
            .with_context(|| format!("cannot read data directory {}", dir.display()))?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|x| x == "log"))
            .collect();
        paths.sort();
        anyhow::ensure!(!paths.is_empty(), "no .log files in {}", dir.display());

        let files = parse_files_parallel(&paths).context("cannot parse shard logs")?;
        let events = merge_streams(files.into_iter().map(|f| f.events).collect());

        let mut ledger = Ledger::new();
        let mut supply: Vec<SupplyPoint> = Vec::new();
        for e in &events {
            let bucket = e.tick / SUPPLY_BUCKET * SUPPLY_BUCKET;
            if supply.last().is_none_or(|p| p.tick != bucket) {
                if let Some(last) = supply.last_mut() {
                    last.total_gold = ledger.total_gold();
                }
                supply.push(SupplyPoint { tick: bucket, total_gold: 0 });
            }
            let _ = ledger.apply(e);
        }
        if let Some(last) = supply.last_mut() {
            last.total_gold = ledger.total_gold();
        }

        Ok(World {
            alerts: run_all(&events, &mut default_detectors()),
            mismatches: find_handoff_mismatches(&events),
            event_count: events.len(),
            ledger,
            supply,
        })
    }
}
