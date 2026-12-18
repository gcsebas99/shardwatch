//! Known-good event parser from exercise 01. You can read it, but the work for this
//! exercise is in `ledger.rs` and `view.rs`.

use std::collections::BTreeMap;
use std::fmt;

/// One parsed log line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub tick: u64,
    pub shard: u8,
    pub seq: u64,
    pub kind: EventKind,
}

/// Everything that can happen in Aethermoor (see docs/LOG_FORMAT.md).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventKind {
    Login {
        player: String,
        gold: u64,
    },
    Logout {
        player: String,
    },
    Zone {
        player: String,
        from: String,
        to: String,
    },
    Kill {
        player: String,
        target: String,
        gold: u64,
    },
    Loot {
        player: String,
        item: String,
        qty: u32,
    },
    VendorSell {
        player: String,
        item: String,
        qty: u32,
        gold: u64,
    },
    VendorBuy {
        player: String,
        item: String,
        qty: u32,
        gold: u64,
    },
    Craft {
        player: String,
        item: String,
        cost: u64,
    },
    Trade {
        id: u64,
        from: String,
        to: String,
        gold: u64,
    },
    Handoff {
        player: String,
        from_shard: u8,
        snapshot_tick: u64,
        gold: u64,
    },
    Chat {
        player: String,
        channel: String,
        msg: String,
    },
}

impl EventKind {
    /// The kind as written in the log, e.g. `"VENDOR_SELL"`.
    pub fn name(&self) -> &'static str {
        match self {
            EventKind::Login { .. } => "LOGIN",
            EventKind::Logout { .. } => "LOGOUT",
            EventKind::Zone { .. } => "ZONE",
            EventKind::Kill { .. } => "KILL",
            EventKind::Loot { .. } => "LOOT",
            EventKind::VendorSell { .. } => "VENDOR_SELL",
            EventKind::VendorBuy { .. } => "VENDOR_BUY",
            EventKind::Craft { .. } => "CRAFT",
            EventKind::Trade { .. } => "TRADE",
            EventKind::Handoff { .. } => "HANDOFF",
            EventKind::Chat { .. } => "CHAT",
        }
    }
}

/// Why a line could not be parsed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    Empty,
    MissingField(&'static str),
    InvalidNumber { field: &'static str, value: String },
    MissingKind,
    UnknownKind(String),
    BadToken(String),
    UnterminatedQuote,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Empty => write!(f, "empty line"),
            ParseError::MissingField(field) => write!(f, "missing field `{field}`"),
            ParseError::InvalidNumber { field, value } => {
                write!(f, "field `{field}` has invalid number {value:?}")
            }
            ParseError::MissingKind => write!(f, "no event kind after the header"),
            ParseError::UnknownKind(kind) => write!(f, "unknown event kind `{kind}`"),
            ParseError::BadToken(tok) => write!(f, "token `{tok}` is not key=value"),
            ParseError::UnterminatedQuote => write!(f, "quoted value is never closed"),
        }
    }
}

impl std::error::Error for ParseError {}

/// Split a line into whitespace-separated tokens, keeping `key="quoted value"` together.
pub(crate) fn tokenize(line: &str) -> Result<Vec<&str>, ParseError> {
    let mut tokens = Vec::new();
    let mut rest = line.trim_start();
    while !rest.is_empty() {
        let end = match rest.find(|c: char| c.is_whitespace() || c == '"') {
            None => rest.len(),
            Some(i) if rest.as_bytes()[i] == b'"' => {
                let close = rest[i + 1..]
                    .find('"')
                    .ok_or(ParseError::UnterminatedQuote)?;
                i + 1 + close + 1
            }
            Some(i) => i,
        };
        tokens.push(&rest[..end]);
        rest = rest[end..].trim_start();
    }
    Ok(tokens)
}

fn header_value<'a>(token: Option<&&'a str>, key: &'static str) -> Result<&'a str, ParseError> {
    token
        .and_then(|t| t.strip_prefix(key))
        .and_then(|t| t.strip_prefix('='))
        .ok_or(ParseError::MissingField(key))
}

fn number<T: std::str::FromStr>(field: &'static str, value: &str) -> Result<T, ParseError> {
    value.parse().map_err(|_| ParseError::InvalidNumber {
        field,
        value: value.to_string(),
    })
}

struct Fields<'a>(Vec<(&'a str, &'a str)>);

impl<'a> Fields<'a> {
    fn text(&self, key: &'static str) -> Result<String, ParseError> {
        self.raw(key).map(str::to_string)
    }
    fn raw(&self, key: &'static str) -> Result<&'a str, ParseError> {
        self.0
            .iter()
            .rev()
            .find(|(k, _)| *k == key)
            .map(|(_, v)| *v)
            .ok_or(ParseError::MissingField(key))
    }
    fn num<T: std::str::FromStr>(&self, key: &'static str) -> Result<T, ParseError> {
        number(key, self.raw(key)?)
    }
}

/// Parse a single log line.
pub fn parse_line(line: &str) -> Result<Event, ParseError> {
    if line.trim().is_empty() {
        return Err(ParseError::Empty);
    }
    let tokens = tokenize(line)?;
    let mut it = tokens.iter();
    let tick = number("tick", header_value(it.next(), "tick")?)?;
    let shard = number("shard", header_value(it.next(), "shard")?)?;
    let seq = number("seq", header_value(it.next(), "seq")?)?;
    let kind_name = *it.next().ok_or(ParseError::MissingKind)?;

    let mut pairs = Vec::new();
    for tok in it {
        let (k, v) = tok
            .split_once('=')
            .ok_or_else(|| ParseError::BadToken(tok.to_string()))?;
        let v = v
            .strip_prefix('"')
            .and_then(|v| v.strip_suffix('"'))
            .unwrap_or(v);
        pairs.push((k, v));
    }
    let f = Fields(pairs);

    let kind = match kind_name {
        "LOGIN" => EventKind::Login {
            player: f.text("player")?,
            gold: f.num("gold")?,
        },
        "LOGOUT" => EventKind::Logout {
            player: f.text("player")?,
        },
        "ZONE" => EventKind::Zone {
            player: f.text("player")?,
            from: f.text("from")?,
            to: f.text("to")?,
        },
        "KILL" => EventKind::Kill {
            player: f.text("player")?,
            target: f.text("target")?,
            gold: f.num("gold")?,
        },
        "LOOT" => EventKind::Loot {
            player: f.text("player")?,
            item: f.text("item")?,
            qty: f.num("qty")?,
        },
        "VENDOR_SELL" => EventKind::VendorSell {
            player: f.text("player")?,
            item: f.text("item")?,
            qty: f.num("qty")?,
            gold: f.num("gold")?,
        },
        "VENDOR_BUY" => EventKind::VendorBuy {
            player: f.text("player")?,
            item: f.text("item")?,
            qty: f.num("qty")?,
            gold: f.num("gold")?,
        },
        "CRAFT" => EventKind::Craft {
            player: f.text("player")?,
            item: f.text("item")?,
            cost: f.num("cost")?,
        },
        "TRADE" => EventKind::Trade {
            id: f.num("id")?,
            from: f.text("from")?,
            to: f.text("to")?,
            gold: f.num("gold")?,
        },
        "HANDOFF" => EventKind::Handoff {
            player: f.text("player")?,
            from_shard: f.num("from_shard")?,
            snapshot_tick: f.num("snapshot_tick")?,
            gold: f.num("gold")?,
        },
        "CHAT" => EventKind::Chat {
            player: f.text("player")?,
            channel: f.text("channel")?,
            msg: f.text("msg")?,
        },
        other => return Err(ParseError::UnknownKind(other.to_string())),
    };
    Ok(Event {
        tick,
        shard,
        seq,
        kind,
    })
}

/// Statistics for a whole log file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Summary {
    pub lines: usize,
    pub events: usize,
    pub malformed: usize,
    pub by_kind: BTreeMap<&'static str, usize>,
    pub first_tick: Option<u64>,
    pub last_tick: Option<u64>,
}

/// Parse every line of `input` and collect statistics. Never panics on bad lines.
pub fn summarize(input: &str) -> Summary {
    let mut s = Summary::default();
    for line in input.lines() {
        s.lines += 1;
        match parse_line(line) {
            Ok(ev) => {
                s.events += 1;
                *s.by_kind.entry(ev.kind.name()).or_default() += 1;
                s.first_tick = Some(s.first_tick.map_or(ev.tick, |t| t.min(ev.tick)));
                s.last_tick = Some(s.last_tick.map_or(ev.tick, |t| t.max(ev.tick)));
            }
            Err(_) => s.malformed += 1,
        }
    }
    s
}
