//! The world ledger: replay events, track every player's gold and whereabouts.

use std::collections::HashMap;
use std::fmt;

use crate::events::Event; // you'll want EventKind too

/// What the ledger knows about one player.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Player {
    pub name: String,
    pub gold: u64,
    /// Last zone seen in a `ZONE` event (`None` until the first one).
    pub zone: Option<String>,
    pub online: bool,
    /// Tick of the last event that involved this player.
    pub last_tick: u64,
    /// Number of applied events that involved this player (a trade counts for both sides).
    pub event_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LedgerError {
    /// The event mentions a player the ledger has never seen (no LOGIN/HANDOFF yet).
    UnknownPlayer { player: String, tick: u64 },
    /// A purchase, craft or trade would take a balance below zero.
    InsufficientGold { player: String, tick: u64, has: u64, needs: u64 },
}

impl fmt::Display for LedgerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let _ = f;
        todo!()
    }
}

impl std::error::Error for LedgerError {}

/// Replays events in order. Rules:
///
/// | Event | Effect |
/// |---|---|
/// | `LOGIN`, `HANDOFF` | create the player if new; set `gold`; `online = true` |
/// | `LOGOUT` | `online = false` |
/// | `ZONE` | `zone = Some(to)` |
/// | `KILL`, `VENDOR_SELL` | `gold += gold` |
/// | `VENDOR_BUY`, `CRAFT` | `gold -= gold/cost`, error if not enough |
/// | `TRADE` | move gold `from` → `to`; both must exist; error if not enough; `from == to` is a no-op that still counts as one event |
/// | `LOOT`, `CHAT` | nothing besides bookkeeping |
///
/// Every successfully applied event updates `last_tick` and `event_count` of each player
/// involved. If `apply` returns an error, **the ledger must be left completely unchanged**.
#[derive(Debug, Default)]
pub struct Ledger {
    players: HashMap<String, Player>,
}

impl Ledger {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn apply(&mut self, event: &Event) -> Result<(), LedgerError> {
        let _ = event;
        todo!()
    }

    pub fn player(&self, name: &str) -> Option<&Player> {
        let _ = name;
        todo!()
    }

    pub fn len(&self) -> usize {
        todo!()
    }

    pub fn is_empty(&self) -> bool {
        todo!()
    }

    /// Sum of every known player's gold.
    pub fn total_gold(&self) -> u64 {
        todo!()
    }

    /// The `n` richest players, gold descending, ties broken by name ascending.
    /// Must not clone any `Player`.
    pub fn richest(&self, n: usize) -> Vec<&Player> {
        let _ = n;
        todo!()
    }

    /// Players whose current zone is `zone`, in any order. Lazy: returns an iterator,
    /// not a `Vec`.
    pub fn in_zone<'a>(&'a self, zone: &'a str) -> impl Iterator<Item = &'a Player> + 'a {
        let _ = zone;
        std::iter::empty() // replace me
    }

    /// Names of online players, sorted ascending.
    pub fn online_players(&self) -> Vec<&str> {
        todo!()
    }
}
