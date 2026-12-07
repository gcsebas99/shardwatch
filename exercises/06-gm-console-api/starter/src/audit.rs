//! Known-good from exercise 05.

use crate::events::{Event, EventKind};
use crate::ledger::Ledger;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mismatch {
    pub player: String,
    /// Tick of the HANDOFF event.
    pub tick: u64,
    /// Destination shard (the one that logged the HANDOFF).
    pub shard: u8,
    pub from_shard: u8,
    pub snapshot_tick: u64,
    /// Gold the HANDOFF says the player arrived with.
    pub carried: u64,
    /// Gold the global ledger says the player had just before arriving.
    pub expected: u64,
}

impl Mismatch {
    /// Positive: gold created out of thin air. Negative: gold lost.
    pub fn duped(&self) -> i64 {
        self.carried as i64 - self.expected as i64
    }
}

/// replay `events` (already globally ordered by `(tick, shard, seq)`) through one
/// `Ledger`. Right before applying each `HANDOFF`, compare its `gold` with the ledger's
/// current balance for that player; if they differ, record a `Mismatch`. A `HANDOFF` for
/// a player the ledger hasn't seen yet is not a mismatch. Ledger errors are ignored.
/// Return mismatches in event order.
pub fn find_handoff_mismatches(events: &[Event]) -> Vec<Mismatch> {
    let mut ledger = Ledger::new();
    let mut found = Vec::new();
    for e in events {
        if let EventKind::Handoff { player, from_shard, snapshot_tick, gold } = &e.kind
            && let Some(p) = ledger.player(player)
            && p.gold != *gold
        {
            found.push(Mismatch {
                player: player.clone(),
                tick: e.tick,
                shard: e.shard,
                from_shard: *from_shard,
                snapshot_tick: *snapshot_tick,
                carried: *gold,
                expected: p.gold,
            });
        }
        let _ = ledger.apply(e);
    }
    found
}
