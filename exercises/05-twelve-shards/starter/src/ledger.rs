//! Known-good ledger from exercise 02.


use std::collections::HashMap;
use std::fmt;

use crate::events::{Event, EventKind};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Player {
    pub name: String,
    pub gold: u64,
    pub zone: Option<String>,
    pub online: bool,
    pub last_tick: u64,
    pub event_count: usize,
}

impl Player {
    fn new(name: &str) -> Self {
        Player { name: name.to_string(), gold: 0, zone: None, online: false, last_tick: 0, event_count: 0 }
    }
    fn touch(&mut self, tick: u64) {
        self.last_tick = tick;
        self.event_count += 1;
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LedgerError {
    UnknownPlayer { player: String, tick: u64 },
    InsufficientGold { player: String, tick: u64, has: u64, needs: u64 },
}

impl fmt::Display for LedgerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LedgerError::UnknownPlayer { player, tick } => write!(f, "tick {tick}: unknown player {player}"),
            LedgerError::InsufficientGold { player, tick, has, needs } => {
                write!(f, "tick {tick}: {player} needs {needs} gold but has {has}")
            }
        }
    }
}

impl std::error::Error for LedgerError {}

#[derive(Debug, Default)]
pub struct Ledger {
    players: HashMap<String, Player>,
}

impl Ledger {
    pub fn new() -> Self {
        Self::default()
    }

    fn existing(&mut self, name: &str, tick: u64) -> Result<&mut Player, LedgerError> {
        self.players
            .get_mut(name)
            .ok_or_else(|| LedgerError::UnknownPlayer { player: name.to_string(), tick })
    }

    fn spend(&mut self, name: &str, tick: u64, amount: u64) -> Result<(), LedgerError> {
        let p = self.existing(name, tick)?;
        p.gold = p.gold.checked_sub(amount).ok_or_else(|| LedgerError::InsufficientGold {
            player: name.to_string(),
            tick,
            has: p.gold,
            needs: amount,
        })?;
        p.touch(tick);
        Ok(())
    }

    pub fn apply(&mut self, event: &Event) -> Result<(), LedgerError> {
        let tick = event.tick;
        match &event.kind {
            EventKind::Login { player, gold } | EventKind::Handoff { player, gold, .. } => {
                let p = self.players.entry(player.clone()).or_insert_with(|| Player::new(player));
                p.gold = *gold;
                p.online = true;
                p.touch(tick);
            }
            EventKind::Logout { player } => {
                let p = self.existing(player, tick)?;
                p.online = false;
                p.touch(tick);
            }
            EventKind::Zone { player, to, .. } => {
                let p = self.existing(player, tick)?;
                p.zone = Some(to.clone());
                p.touch(tick);
            }
            EventKind::Kill { player, gold, .. } | EventKind::VendorSell { player, gold, .. } => {
                let p = self.existing(player, tick)?;
                p.gold += gold;
                p.touch(tick);
            }
            EventKind::VendorBuy { player, gold: amount, .. } | EventKind::Craft { player, cost: amount, .. } => {
                self.spend(player, tick, *amount)?;
            }
            EventKind::Loot { player, .. } | EventKind::Chat { player, .. } => {
                self.existing(player, tick)?.touch(tick);
            }
            EventKind::Trade { from, to, gold, .. } => {
                if from == to {
                    self.existing(from, tick)?.touch(tick);
                    return Ok(());
                }
                let [Some(sender), Some(receiver)] = self.players.get_disjoint_mut([from.as_str(), to.as_str()]) else {
                    let missing = if self.players.contains_key(from) { to } else { from };
                    return Err(LedgerError::UnknownPlayer { player: missing.clone(), tick });
                };
                if sender.gold < *gold {
                    return Err(LedgerError::InsufficientGold {
                        player: from.clone(),
                        tick,
                        has: sender.gold,
                        needs: *gold,
                    });
                }
                sender.gold -= gold;
                receiver.gold += gold;
                sender.touch(tick);
                receiver.touch(tick);
            }
        }
        Ok(())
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

    pub fn total_gold(&self) -> u64 {
        self.players.values().map(|p| p.gold).sum()
    }

    pub fn richest(&self, n: usize) -> Vec<&Player> {
        let mut all: Vec<&Player> = self.players.values().collect();
        all.sort_by(|a, b| b.gold.cmp(&a.gold).then_with(|| a.name.cmp(&b.name)));
        all.truncate(n);
        all
    }

    pub fn in_zone<'a>(&'a self, zone: &'a str) -> impl Iterator<Item = &'a Player> + 'a {
        self.players.values().filter(move |p| p.zone.as_deref() == Some(zone))
    }

    pub fn online_players(&self) -> Vec<&str> {
        let mut names: Vec<&str> = self.players.values().filter(|p| p.online).map(|p| p.name.as_str()).collect();
        names.sort_unstable();
        names
    }
}
