//! Known-good `detect` module from exercise 03.


use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

use crate::events::{Event, EventKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Severity {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Alert {
    pub detector: &'static str,
    pub player: String,
    pub tick: u64,
    pub severity: Severity,
    pub detail: String,
}

pub trait Detector {
    fn name(&self) -> &'static str;
    fn observe(&mut self, event: &Event) -> Vec<Alert>;
    fn finish(&mut self) -> Vec<Alert> {
        Vec::new()
    }
}

#[derive(Debug, Clone)]
pub struct LargeTrade {
    pub threshold: u64,
}

impl Detector for LargeTrade {
    fn name(&self) -> &'static str {
        "large_trade"
    }
    fn observe(&mut self, event: &Event) -> Vec<Alert> {
        let EventKind::Trade { from, to, gold, .. } = &event.kind else { return Vec::new() };
        if *gold < self.threshold {
            return Vec::new();
        }
        let severity = if *gold >= self.threshold.saturating_mul(2) { Severity::High } else { Severity::Medium };
        vec![Alert {
            detector: self.name(),
            player: from.clone(),
            tick: event.tick,
            severity,
            detail: format!("sent {gold} gold to {to} in one trade"),
        }]
    }
}

#[derive(Debug, Clone)]
pub struct FanOut {
    pub min_recipients: usize,
    pub window: u64,
    recent: HashMap<String, VecDeque<(u64, String)>>,
}

impl FanOut {
    pub fn new(min_recipients: usize, window: u64) -> Self {
        FanOut { min_recipients, window, recent: HashMap::new() }
    }
}

impl Detector for FanOut {
    fn name(&self) -> &'static str {
        "fan_out"
    }
    fn observe(&mut self, event: &Event) -> Vec<Alert> {
        let EventKind::Trade { from, to, .. } = &event.kind else { return Vec::new() };
        let t = event.tick;
        let history = self.recent.entry(from.clone()).or_default();
        while history.front().is_some_and(|(old, _)| t - old >= self.window) {
            history.pop_front();
        }
        history.push_back((t, to.clone()));
        let distinct: HashSet<&str> = history.iter().map(|(_, r)| r.as_str()).collect();
        if distinct.len() < self.min_recipients {
            return Vec::new();
        }
        let n = distinct.len();
        let since = history.front().map_or(t, |(t0, _)| *t0);
        history.clear();
        vec![Alert {
            detector: "fan_out",
            player: from.clone(),
            tick: t,
            severity: Severity::High,
            detail: format!("paid {n} different players in {} ticks", t - since),
        }]
    }
}

#[derive(Debug, Clone)]
pub struct Velocity {
    pub max_gain: u64,
    pub window: u64,
    recent: HashMap<String, VecDeque<(u64, u64)>>,
}

impl Velocity {
    pub fn new(max_gain: u64, window: u64) -> Self {
        Velocity { max_gain, window, recent: HashMap::new() }
    }
}

impl Detector for Velocity {
    fn name(&self) -> &'static str {
        "velocity"
    }
    fn observe(&mut self, event: &Event) -> Vec<Alert> {
        let EventKind::Trade { to, gold, .. } = &event.kind else { return Vec::new() };
        let t = event.tick;
        let history = self.recent.entry(to.clone()).or_default();
        while history.front().is_some_and(|(old, _)| t - old >= self.window) {
            history.pop_front();
        }
        history.push_back((t, *gold));
        let sum: u64 = history.iter().map(|(_, g)| g).sum();
        if sum <= self.max_gain {
            return Vec::new();
        }
        history.clear();
        vec![Alert {
            detector: "velocity",
            player: to.clone(),
            tick: t,
            severity: Severity::Medium,
            detail: format!("received {sum} gold within {} ticks", self.window),
        }]
    }
}

#[derive(Debug, Clone, Default)]
struct Flows {
    received: u64,
    earned: u64,
    last_tick: u64,
}

#[derive(Debug, Clone)]
pub struct Hoarder {
    pub min_received: u64,
    flows: BTreeMap<String, Flows>,
}

impl Hoarder {
    pub fn new(min_received: u64) -> Self {
        Hoarder { min_received, flows: BTreeMap::new() }
    }
    fn seen(&mut self, player: &str, tick: u64) -> &mut Flows {
        let f = self.flows.entry(player.to_string()).or_default();
        f.last_tick = f.last_tick.max(tick);
        f
    }
}

impl Detector for Hoarder {
    fn name(&self) -> &'static str {
        "hoarder"
    }
    fn observe(&mut self, event: &Event) -> Vec<Alert> {
        let t = event.tick;
        match &event.kind {
            EventKind::Trade { from, to, gold, .. } => {
                self.seen(from, t);
                self.seen(to, t).received += gold;
            }
            EventKind::Kill { player, gold, .. } | EventKind::VendorSell { player, gold, .. } => {
                self.seen(player, t).earned += gold;
            }
            EventKind::Login { player, .. }
            | EventKind::Logout { player }
            | EventKind::Zone { player, .. }
            | EventKind::Loot { player, .. }
            | EventKind::VendorBuy { player, .. }
            | EventKind::Craft { player, .. }
            | EventKind::Handoff { player, .. }
            | EventKind::Chat { player, .. } => {
                self.seen(player, t);
            }
        }
        Vec::new()
    }
    fn finish(&mut self) -> Vec<Alert> {
        self.flows
            .iter()
            .filter(|(_, f)| f.received >= self.min_received && f.received > 2 * f.earned)
            .map(|(name, f)| Alert {
                detector: "hoarder",
                player: name.clone(),
                tick: f.last_tick,
                severity: Severity::Low,
                detail: format!("received {} gold from players but earned only {}", f.received, f.earned),
            })
            .collect()
    }
}

pub fn run_all(events: &[Event], detectors: &mut [Box<dyn Detector>]) -> Vec<Alert> {
    let mut alerts = Vec::new();
    for event in events {
        for d in detectors.iter_mut() {
            alerts.extend(d.observe(event));
        }
    }
    for d in detectors.iter_mut() {
        alerts.extend(d.finish());
    }
    alerts.sort_by(|a, b| (a.tick, a.detector, &a.player).cmp(&(b.tick, b.detector, &b.player)));
    alerts
}
