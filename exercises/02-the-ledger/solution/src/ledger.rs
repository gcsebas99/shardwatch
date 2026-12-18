//! The world ledger: replay events, track every player's gold and whereabouts.

use std::collections::HashMap;
use std::fmt;

use crate::EventKind;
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
    InsufficientGold {
        player: String,
        tick: u64,
        has: u64,
        needs: u64,
    },
    /// Gold count overflows
    GoldOverflow { player: String, tick: u64 },
}

impl fmt::Display for LedgerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LedgerError::UnknownPlayer { player, tick } => {
                write!(f, "Unknown player `{player:?}` - tick {tick}")
            }
            LedgerError::InsufficientGold {
                player,
                tick,
                has,
                needs,
            } => {
                write!(
                    f,
                    "Insufficient gold for `{player:?}` - tick {tick} (player has {has}, but needs {needs})"
                )
            }
            LedgerError::GoldOverflow { player, tick } => {
                write!(f, "Gold overflows for `{player:?}` - tick {tick}")
            }
        }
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

    fn record_event(player: &mut Player, tick: u64) {
        player.last_tick = tick;
        player.event_count += 1;
    }

    pub fn apply(&mut self, event: &Event) -> Result<(), LedgerError> {
        // match action based on action kind
        // check errors first, if found, return porper error
        // if no errors then apply effects in ledger
        match &event.kind {
            EventKind::Login { player, gold } | EventKind::Handoff { player, gold, .. } => {
                if let Some(existing_player) = self.players.get_mut(player) {
                    existing_player.gold = *gold;
                    existing_player.online = true;
                    Self::record_event(existing_player, event.tick);
                } else {
                    let new_player = Player {
                        name: player.clone(),
                        gold: *gold,
                        zone: None,
                        online: true,
                        last_tick: event.tick,
                        event_count: 1,
                    };
                    self.players.insert(player.clone(), new_player);
                }
                Ok(())
            }
            EventKind::Logout { player } => {
                let Some(existing_player) = self.players.get_mut(player) else {
                    return Err(LedgerError::UnknownPlayer {
                        player: player.clone(),
                        tick: event.tick,
                    });
                };
                existing_player.online = false;
                Self::record_event(existing_player, event.tick);
                Ok(())
            }
            EventKind::Zone { player, to, .. } => {
                let Some(existing_player) = self.players.get_mut(player) else {
                    return Err(LedgerError::UnknownPlayer {
                        player: player.clone(),
                        tick: event.tick,
                    });
                };
                existing_player.zone = Some(to.clone());
                Self::record_event(existing_player, event.tick);
                Ok(())
            }
            EventKind::Kill { player, gold, .. } | EventKind::VendorSell { player, gold, .. } => {
                let Some(existing_player) = self.players.get_mut(player) else {
                    return Err(LedgerError::UnknownPlayer {
                        player: player.clone(),
                        tick: event.tick,
                    });
                };
                let new_gold =
                    existing_player
                        .gold
                        .checked_add(*gold)
                        .ok_or(LedgerError::GoldOverflow {
                            player: player.clone(),
                            tick: event.tick,
                        })?;
                existing_player.gold = new_gold;
                Self::record_event(existing_player, event.tick);
                Ok(())
            }
            EventKind::VendorBuy { player, gold, .. } => {
                let Some(existing_player) = self.players.get_mut(player) else {
                    return Err(LedgerError::UnknownPlayer {
                        player: player.clone(),
                        tick: event.tick,
                    });
                };
                if existing_player.gold < *gold {
                    return Err(LedgerError::InsufficientGold {
                        player: player.clone(),
                        tick: event.tick,
                        has: existing_player.gold,
                        needs: *gold,
                    });
                }
                existing_player.gold -= gold;
                Self::record_event(existing_player, event.tick);
                Ok(())
            }
            EventKind::Craft { player, cost, .. } => {
                let Some(existing_player) = self.players.get_mut(player) else {
                    return Err(LedgerError::UnknownPlayer {
                        player: player.clone(),
                        tick: event.tick,
                    });
                };
                if existing_player.gold < *cost {
                    return Err(LedgerError::InsufficientGold {
                        player: player.clone(),
                        tick: event.tick,
                        has: existing_player.gold,
                        needs: *cost,
                    });
                }
                existing_player.gold -= cost;
                Self::record_event(existing_player, event.tick);
                Ok(())
            }
            EventKind::Trade { from, to, gold, .. } => {
                if from == to {
                    let Some(player) = self.players.get_mut(from) else {
                        return Err(LedgerError::UnknownPlayer {
                            player: from.clone(),
                            tick: event.tick,
                        });
                    };
                    Self::record_event(player, event.tick);
                    return Ok(());
                }
                match self.players.get_disjoint_mut([from, to]) {
                    [Some(p1), Some(p2)] => {
                        let new_from_gold =
                            p1.gold
                                .checked_sub(*gold)
                                .ok_or(LedgerError::InsufficientGold {
                                    player: from.clone(),
                                    tick: event.tick,
                                    has: p1.gold,
                                    needs: *gold,
                                })?;
                        let new_to_gold =
                            p2.gold
                                .checked_add(*gold)
                                .ok_or(LedgerError::GoldOverflow {
                                    player: to.clone(),
                                    tick: event.tick,
                                })?;
                        p1.gold = new_from_gold;
                        p2.gold = new_to_gold;
                        Self::record_event(p1, event.tick);
                        Self::record_event(p2, event.tick);
                        Ok(())
                    }
                    [None, Some(_)] | [None, None] => Err(LedgerError::UnknownPlayer {
                        player: from.clone(),
                        tick: event.tick,
                    }),
                    [Some(_), None] => Err(LedgerError::UnknownPlayer {
                        player: to.clone(),
                        tick: event.tick,
                    }),
                }
            }
            EventKind::Loot { player, .. } | EventKind::Chat { player, .. } => {
                let Some(existing_player) = self.players.get_mut(player) else {
                    return Err(LedgerError::UnknownPlayer {
                        player: player.clone(),
                        tick: event.tick,
                    });
                };
                Self::record_event(existing_player, event.tick);
                Ok(())
            }
        }
    }

    pub fn player(&self, name: &str) -> Option<&Player> {
        self.players.get(name)
    }

    pub fn len(&self) -> usize {
        self.players.len()
    }

    pub fn is_empty(&self) -> bool {
        self.players.len() == 0
    }

    /// Sum of every known player's gold.
    pub fn total_gold(&self) -> u64 {
        if self.players.is_empty() {
            return 0;
        }
        self.players.values().fold(0, |acc, val| acc + val.gold)
    }

    /// The `n` richest players, gold descending, ties broken by name ascending.
    /// Must not clone any `Player`.
    pub fn richest(&self, n: usize) -> Vec<&Player> {
        let mut sorted_players: Vec<&Player> = self.players.values().collect();
        sorted_players.sort_by(|a, b| b.gold.cmp(&a.gold).then(a.name.cmp(&b.name)));
        sorted_players.truncate(n);
        sorted_players
    }

    /// Players whose current zone is `zone`, in any order. Lazy: returns an iterator,
    /// not a `Vec`.
    pub fn in_zone<'a>(&'a self, zone: &'a str) -> impl Iterator<Item = &'a Player> + 'a {
        self.players
            .values()
            .filter(move |player| player.zone.as_deref() == Some(zone))
    }

    /// Names of online players, sorted ascending.
    pub fn online_players(&self) -> Vec<&str> {
        let mut names: Vec<&str> = self
            .players
            .values()
            .filter(|player| player.online)
            .map(|player| player.name.as_str())
            .collect();
        names.sort_unstable();
        names
    }
}
