//! Data parallelism with rayon.

use std::collections::HashMap;

use crate::events::{Event, EventKind};

/// Given: gold that entered the economy through each player (`KILL` + `VENDOR_SELL`).
pub fn gold_earned_sequential(events: &[Event]) -> HashMap<String, u64> {
    let mut map = HashMap::new();
    for e in events {
        if let EventKind::Kill { player, gold, .. } | EventKind::VendorSell { player, gold, .. } = &e.kind {
            *map.entry(player.clone()).or_insert(0) += gold;
        }
    }
    map
}

/// TODO: the same with rayon (`par_iter` + `fold` + `reduce`). Must return exactly what
/// `gold_earned_sequential` returns.
pub fn gold_earned_parallel(events: &[Event]) -> HashMap<String, u64> {
    let _ = events;
    todo!()
}
