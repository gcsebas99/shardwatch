//! The global audit: replay every shard as one world and check each HANDOFF.

use crate::events::Event;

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

/// TODO: replay `events` (already globally ordered by `(tick, shard, seq)`) through one
/// `Ledger`. Right before applying each `HANDOFF`, compare its `gold` with the ledger's
/// current balance for that player; if they differ, record a `Mismatch`. A `HANDOFF` for
/// a player the ledger hasn't seen yet is not a mismatch. Ledger errors are ignored.
/// Return mismatches in event order.
pub fn find_handoff_mismatches(events: &[Event]) -> Vec<Mismatch> {
    let _ = events;
    todo!()
}
