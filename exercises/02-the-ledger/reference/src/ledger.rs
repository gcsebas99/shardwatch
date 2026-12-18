//! The world ledger: replay events, track every player's gold and whereabouts.

use std::collections::HashMap;
use std::fmt;

use crate::events::{Event, EventKind};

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

impl Player {
    fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            gold: 0,
            zone: None,
            online: false,
            last_tick: 0,
            event_count: 0,
        }
    }

    /// Bookkeeping shared by every successfully applied event.
    fn touch(&mut self, tick: u64) {
        self.last_tick = tick;
        self.event_count += 1;
    }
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
    /// A credit would push a balance past `u64::MAX`.
    GoldOverflow {
        player: String,
        tick: u64,
        has: u64,
        adds: u64,
    },
}

impl fmt::Display for LedgerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownPlayer { player, tick } => {
                write!(
                    f,
                    "tick {tick}: unknown player {player} (no LOGIN or HANDOFF yet)"
                )
            }
            Self::InsufficientGold {
                player,
                tick,
                has,
                needs,
            } => {
                write!(f, "tick {tick}: {player} needs {needs} gold but has {has}")
            }
            Self::GoldOverflow {
                player,
                tick,
                has,
                adds,
            } => {
                write!(
                    f,
                    "tick {tick}: adding {adds} gold to {player} (has {has}) overflows"
                )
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

    /// Apply one event. Every arm validates first and mutates only once nothing can fail,
    /// so an `Err` always leaves the ledger untouched.
    pub fn apply(&mut self, event: &Event) -> Result<(), LedgerError> {
        let tick = event.tick;
        match &event.kind {
            EventKind::Login { player, gold } | EventKind::Handoff { player, gold, .. } => {
                // `entry` needs an owned key, so this clones the name on every LOGIN and
                // HANDOFF. They're rare next to KILL/CHAT, so the simple version wins.
                let p = self
                    .players
                    .entry(player.clone())
                    .or_insert_with(|| Player::new(player));
                p.gold = *gold;
                p.online = true;
                p.touch(tick);
            }
            EventKind::Logout { player } => {
                let p = self.known_mut(player, tick)?;
                p.online = false;
                p.touch(tick);
            }
            EventKind::Zone { player, to, .. } => {
                let p = self.known_mut(player, tick)?;
                p.zone = Some(to.clone());
                p.touch(tick);
            }
            EventKind::Kill { player, gold, .. } | EventKind::VendorSell { player, gold, .. } => {
                let p = self.known_mut(player, tick)?;
                p.gold = credited(p, *gold, tick)?;
                p.touch(tick);
            }
            EventKind::VendorBuy {
                player,
                gold: amount,
                ..
            }
            | EventKind::Craft {
                player,
                cost: amount,
                ..
            } => {
                let p = self.known_mut(player, tick)?;
                p.gold = debited(p, *amount, tick)?;
                p.touch(tick);
            }
            EventKind::Trade { from, to, .. } if from == to => {
                self.known_mut(from, tick)?.touch(tick);
            }
            EventKind::Trade { from, to, gold, .. } => {
                // Keys differ (handled above), so get_disjoint_mut can't panic.
                match self.players.get_disjoint_mut([from.as_str(), to.as_str()]) {
                    [None, _] => return Err(unknown(from, tick)),
                    [_, None] => return Err(unknown(to, tick)),
                    [Some(src), Some(dst)] => {
                        // Compute both balances before writing either one.
                        let src_gold = debited(src, *gold, tick)?;
                        let dst_gold = credited(dst, *gold, tick)?;
                        src.gold = src_gold;
                        dst.gold = dst_gold;
                        src.touch(tick);
                        dst.touch(tick);
                    }
                }
            }
            EventKind::Loot { player, .. } | EventKind::Chat { player, .. } => {
                self.known_mut(player, tick)?.touch(tick);
            }
        }
        Ok(())
    }

    /// A player that must already exist.
    fn known_mut(&mut self, name: &str, tick: u64) -> Result<&mut Player, LedgerError> {
        self.players
            .get_mut(name)
            .ok_or_else(|| unknown(name, tick))
    }

    pub fn player(&self, name: &str) -> Option<&Player> {
        self.players.get(name)
    }

    pub fn len(&self) -> usize {
        self.players.len()
    }

    pub fn is_empty(&self) -> bool {
        self.players.is_empty()
    }

    /// Sum of every known player's gold. Saturates at `u64::MAX` instead of overflowing.
    pub fn total_gold(&self) -> u64 {
        self.players
            .values()
            .map(|p| p.gold)
            .fold(0, u64::saturating_add)
    }

    /// The `n` richest players, gold descending, ties broken by name ascending.
    /// Must not clone any `Player`.
    pub fn richest(&self, n: usize) -> Vec<&Player> {
        let mut players: Vec<&Player> = self.players.values().collect();
        players.sort_unstable_by(|a, b| b.gold.cmp(&a.gold).then_with(|| a.name.cmp(&b.name)));
        players.truncate(n);
        players
    }

    /// Players whose current zone is `zone`, in any order. Lazy: returns an iterator,
    /// not a `Vec`.
    pub fn in_zone<'a>(&'a self, zone: &'a str) -> impl Iterator<Item = &'a Player> + 'a {
        self.players
            .values()
            .filter(move |p| p.zone.as_deref() == Some(zone))
    }

    /// Names of online players, sorted ascending.
    pub fn online_players(&self) -> Vec<&str> {
        let mut names: Vec<&str> = self
            .players
            .values()
            .filter(|p| p.online)
            .map(|p| p.name.as_str())
            .collect();
        names.sort_unstable();
        names
    }
}

fn unknown(player: &str, tick: u64) -> LedgerError {
    LedgerError::UnknownPlayer {
        player: player.to_string(),
        tick,
    }
}

/// `p.gold + amount`, or an error. Reads only, so callers can validate before writing.
fn credited(p: &Player, amount: u64, tick: u64) -> Result<u64, LedgerError> {
    p.gold
        .checked_add(amount)
        .ok_or_else(|| LedgerError::GoldOverflow {
            player: p.name.clone(),
            tick,
            has: p.gold,
            adds: amount,
        })
}

/// `p.gold - amount`, or an error. Reads only, so callers can validate before writing.
fn debited(p: &Player, amount: u64, tick: u64) -> Result<u64, LedgerError> {
    p.gold
        .checked_sub(amount)
        .ok_or_else(|| LedgerError::InsufficientGold {
            player: p.name.clone(),
            tick,
            has: p.gold,
            needs: amount,
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse_line;

    fn ledger(lines: &[&str]) -> Ledger {
        let mut l = Ledger::new();
        for line in lines {
            l.apply(&parse_line(line).unwrap()).unwrap();
        }
        l
    }

    fn apply(l: &mut Ledger, line: &str) -> Result<(), LedgerError> {
        l.apply(&parse_line(line).unwrap())
    }

    #[test]
    fn credit_overflow_is_an_error_not_a_panic() {
        let mut l = ledger(&["tick=1 shard=0 seq=1 LOGIN player=A gold=18446744073709551615"]);
        let before = l.player("A").unwrap().clone();
        let err = apply(&mut l, "tick=2 shard=0 seq=2 KILL player=A target=x gold=1");
        assert!(matches!(err, Err(LedgerError::GoldOverflow { .. })));
        assert_eq!(l.player("A").unwrap(), &before);
    }

    #[test]
    fn trade_into_a_full_purse_leaves_the_sender_untouched() {
        let mut l = ledger(&[
            "tick=1 shard=0 seq=1 LOGIN player=A gold=5",
            "tick=1 shard=0 seq=2 LOGIN player=B gold=18446744073709551615",
        ]);
        let err = apply(&mut l, "tick=2 shard=0 seq=3 TRADE id=1 from=A to=B gold=5");
        assert!(matches!(err, Err(LedgerError::GoldOverflow { .. })));
        assert_eq!(l.player("A").unwrap().gold, 5);
        assert_eq!(l.player("A").unwrap().event_count, 1);
    }

    #[test]
    fn total_gold_saturates() {
        let l = ledger(&[
            "tick=1 shard=0 seq=1 LOGIN player=A gold=18446744073709551615",
            "tick=1 shard=0 seq=2 LOGIN player=B gold=1",
        ]);
        assert_eq!(l.total_gold(), u64::MAX);
    }

    #[test]
    fn richest_breaks_ties_by_name_regardless_of_insertion_order() {
        let l = ledger(&[
            "tick=1 shard=0 seq=1 LOGIN player=Zed gold=1",
            "tick=1 shard=0 seq=2 LOGIN player=Amy gold=1",
            "tick=1 shard=0 seq=3 LOGIN player=Kai gold=1",
        ]);
        let names: Vec<&str> = l.richest(3).iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["Amy", "Kai", "Zed"]);
    }
}
