//! Fraud detectors. Each one watches the event stream and raises `Alert`s.

use crate::events::Event;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Severity {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Alert {
    /// `Detector::name()` of the detector that raised it.
    pub detector: &'static str,
    pub player: String,
    pub tick: u64,
    pub severity: Severity,
    /// Free text for humans, e.g. "sent gold to 6 players in 40 ticks".
    pub detail: String,
}

/// A streaming detector: it sees every event once, in order, and may keep state.
pub trait Detector {
    /// Short machine name, e.g. `"fan_out"`.
    fn name(&self) -> &'static str;

    /// Look at one event; return any alerts it triggers (usually none).
    fn observe(&mut self, event: &Event) -> Vec<Alert>;

    /// Called once after the last event. Detectors that need the whole stream
    /// (like `Hoarder`) report here. Most detectors don't need to override this.
    fn finish(&mut self) -> Vec<Alert> {
        Vec::new()
    }
}

/// **`large_trade`**: a single `TRADE` of at least `threshold` gold.
/// Alert on the *sender*. `Medium` if `gold >= threshold`, `High` if `gold >= 2 * threshold`.
#[derive(Debug, Clone)]
pub struct LargeTrade {
    pub threshold: u64,
}

/// **`fan_out`**: one sender pays many *distinct* recipients in a short time,
/// the classic "selling gold to customers" pattern.
///
/// For each `TRADE` sent by S at tick `t`: forget S's earlier trades with
/// `t - earlier_tick >= window`, record this one, and if S's remembered trades now
/// reach `min_recipients` distinct recipients, raise a `High` alert on S at tick `t`
/// and clear S's history (so the next alert needs a fresh burst).
#[derive(Debug, Clone)]
pub struct FanOut {
    pub min_recipients: usize,
    pub window: u64,
    // add private state fields here; build values with `FanOut::new`
}

impl FanOut {
    pub fn new(min_recipients: usize, window: u64) -> Self {
        let _ = (min_recipients, window);
        todo!()
    }
}

/// **`velocity`**: a player *receives* a lot of gold through trades in a short time.
///
/// For each `TRADE` received by R at tick `t`: forget R's earlier received trades with
/// `t - earlier_tick >= window`, record this one, and if the remembered gold sums to
/// **more than** `max_gain`, raise a `Medium` alert on R at tick `t` and clear R's history.
#[derive(Debug, Clone)]
pub struct Velocity {
    pub max_gain: u64,
    pub window: u64,
    // private state here
}

impl Velocity {
    pub fn new(max_gain: u64, window: u64) -> Self {
        let _ = (max_gain, window);
        todo!()
    }
}

/// **`hoarder`**: someone who gets rich from other players, not from playing.
///
/// Track, per player, gold *received* via `TRADE` and gold *earned* via `KILL` and
/// `VENDOR_SELL`. At `finish()`, raise a `Low` alert for every player with
/// `received >= min_received` **and** `received > 2 * earned`. The alert's tick is the
/// last tick at which that player appeared in any event. Alerts come out sorted by
/// player name.
#[derive(Debug, Clone)]
pub struct Hoarder {
    pub min_received: u64,
    // private state here
}

impl Hoarder {
    pub fn new(min_received: u64) -> Self {
        let _ = min_received;
        todo!()
    }
}

// TODO: `impl Detector for ...` for all four detectors.

/// Feed every event to every detector (in event order), then call `finish` on each.
/// Return all alerts sorted by `(tick, detector, player)`.
pub fn run_all(events: &[Event], detectors: &mut [Box<dyn Detector>]) -> Vec<Alert> {
    let _ = (events, detectors);
    todo!()
}
