//! Shardwatch, exercise 01: turn raw Aethermoor log lines into typed events.
//!
//! The types below are the contract the acceptance tests use. Implement every
//! `todo!()`. You may add private helpers, modules and your own unit tests freely.

use std::collections::BTreeMap;
use std::collections::HashMap;
use std::fmt;
use std::str::FromStr;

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
    /// The line is empty or only whitespace.
    Empty,
    /// A required header or body field is absent. Holds the field name, e.g. `"player"`.
    /// The header (`tick`, `shard`, `seq`) must be the first three tokens, in order;
    /// if the first token isn't `tick=...` that's `MissingField("tick")`, and so on.
    MissingField(&'static str),
    /// A field that should be a number isn't one (or doesn't fit its type).
    InvalidNumber { field: &'static str, value: String },
    /// The header is fine but there is no event kind after it.
    MissingKind,
    /// The kind token isn't one we know, e.g. `"TRAED"`.
    UnknownKind(String),
    /// A body token without `=` in it.
    BadToken(String),
    /// A quoted value (`msg="...`) never closes.
    UnterminatedQuote,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Empty => write!(f, "Empty line."),
            ParseError::MissingField(field) => write!(f, "Missing field: `{field}`."),
            ParseError::InvalidNumber { field, value } => {
                write!(f, "Invalid number `{value:?}` for `{field}`.")
            }
            ParseError::MissingKind => write!(f, "Kind was not found."),
            ParseError::UnknownKind(u_kind) => write!(f, "Kind `{u_kind}` is not recognized."),
            ParseError::BadToken(token) => write!(f, "Token `{token}` has no shape key=value."),
            ParseError::UnterminatedQuote => write!(f, "A quote was not closed properly."),
        }
    }
}

impl std::error::Error for ParseError {}

/// Parse a single log line.
pub fn parse_line(line: &str) -> Result<Event, ParseError> {
    // 1. Validate input
    if line.trim().is_empty() {
        return Err(ParseError::Empty);
    }

    // 2. Tokenize
    let tokens = tokenize(line)?;

    // 3. Parse header
    let tick_token = tokens.first().ok_or(ParseError::MissingField("tick"))?;

    let shard_token = tokens.get(1).ok_or(ParseError::MissingField("shard"))?;

    let seq_token = tokens.get(2).ok_or(ParseError::MissingField("seq"))?;

    let tick = parse_header_number::<u64>(tick_token, "tick")?;
    let shard = parse_header_number::<u8>(shard_token, "shard")?;
    let seq = parse_header_number::<u64>(seq_token, "seq")?;

    // 4. Identify event kind
    let kind_token = tokens.get(3).ok_or(ParseError::MissingKind)?;

    // 5. Parse body fields
    let fields = parse_fields(&tokens[4..])?;

    // 6. Build EventKind
    let kind = match kind_token.as_str() {
        "LOGIN" => EventKind::Login {
            player: required_field(&fields, "player")?,
            gold: required_number(&fields, "gold")?,
        },

        "LOGOUT" => EventKind::Logout {
            player: required_field(&fields, "player")?,
        },

        "ZONE" => EventKind::Zone {
            player: required_field(&fields, "player")?,
            from: required_field(&fields, "from")?,
            to: required_field(&fields, "to")?,
        },

        "KILL" => EventKind::Kill {
            player: required_field(&fields, "player")?,
            target: required_field(&fields, "target")?,
            gold: required_number(&fields, "gold")?,
        },

        "LOOT" => EventKind::Loot {
            player: required_field(&fields, "player")?,
            item: required_field(&fields, "item")?,
            qty: required_number(&fields, "qty")?,
        },

        "VENDOR_SELL" => EventKind::VendorSell {
            player: required_field(&fields, "player")?,
            item: required_field(&fields, "item")?,
            qty: required_number(&fields, "qty")?,
            gold: required_number(&fields, "gold")?,
        },

        "VENDOR_BUY" => EventKind::VendorBuy {
            player: required_field(&fields, "player")?,
            item: required_field(&fields, "item")?,
            qty: required_number(&fields, "qty")?,
            gold: required_number(&fields, "gold")?,
        },

        "CRAFT" => EventKind::Craft {
            player: required_field(&fields, "player")?,
            item: required_field(&fields, "item")?,
            cost: required_number(&fields, "cost")?,
        },

        "TRADE" => EventKind::Trade {
            id: required_number(&fields, "id")?,
            from: required_field(&fields, "from")?,
            to: required_field(&fields, "to")?,
            gold: required_number(&fields, "gold")?,
        },

        "HANDOFF" => EventKind::Handoff {
            player: required_field(&fields, "player")?,
            from_shard: required_number(&fields, "from_shard")?,
            snapshot_tick: required_number(&fields, "snapshot_tick")?,
            gold: required_number(&fields, "gold")?,
        },

        "CHAT" => EventKind::Chat {
            player: required_field(&fields, "player")?,
            channel: required_field(&fields, "channel")?,
            msg: required_field(&fields, "msg")?,
        },

        _ => return Err(ParseError::UnknownKind(kind_token.clone())),
    };

    // 7. Build final Event
    Ok(Event {
        tick,
        shard,
        seq,
        kind,
    })
}

fn tokenize(line: &str) -> Result<Vec<String>, ParseError> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;

    for ch in line.chars() {
        match ch {
            '"' => {
                in_quotes = !in_quotes;
            }
            c if c.is_whitespace() && !in_quotes => {
                if !current.is_empty() {
                    tokens.push(std::mem::take(&mut current));
                }
            }
            _ => {
                current.push(ch);
            }
        }
    }

    if in_quotes {
        return Err(ParseError::UnterminatedQuote);
    }

    if !current.is_empty() {
        tokens.push(current);
    }

    Ok(tokens)
}

fn parse_header_number<T: FromStr>(token: &str, field: &'static str) -> Result<T, ParseError> {
    let Some(value) = token.strip_prefix(&format!("{field}=")) else {
        return Err(ParseError::MissingField(field));
    };

    value.parse::<T>().map_err(|_| ParseError::InvalidNumber {
        field,
        value: value.to_string(),
    })
}

fn parse_fields(tokens: &[String]) -> Result<HashMap<String, String>, ParseError> {
    let mut fields = HashMap::new();

    for token in tokens {
        let Some((key, value)) = token.split_once('=') else {
            return Err(ParseError::BadToken(token.clone()));
        };

        fields.insert(key.to_string(), value.to_string());
    }

    Ok(fields)
}

fn required_field(
    fields: &HashMap<String, String>,
    field: &'static str,
) -> Result<String, ParseError> {
    fields
        .get(field)
        .cloned()
        .ok_or(ParseError::MissingField(field))
}

fn required_number<T: FromStr>(
    fields: &HashMap<String, String>,
    field: &'static str,
) -> Result<T, ParseError> {
    let value = required_field(fields, field)?;

    value
        .parse::<T>()
        .map_err(|_| ParseError::InvalidNumber { field, value })
}

/// Statistics for a whole log file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Summary {
    /// Number of lines in the input (as counted by `str::lines`).
    pub lines: usize,
    /// Lines that parsed successfully.
    pub events: usize,
    /// Lines that failed to parse (including empty lines).
    pub malformed: usize,
    /// Successfully parsed events per kind name (`"TRADE"` -> 412, ...).
    pub by_kind: BTreeMap<&'static str, usize>,
    /// Smallest and largest tick among successfully parsed events.
    pub first_tick: Option<u64>,
    pub last_tick: Option<u64>,
}

/// Parse every line of `input` and collect statistics. Never panics on bad lines.
pub fn summarize(input: &str) -> Summary {
    let mut events: usize = 0;
    let mut malformed: usize = 0;
    let mut by_kind: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut first_tick: Option<u64> = None;
    let mut last_tick: Option<u64> = None;
    // iterate lines
    for line in input.lines() {
        // increment events or malformed counter
        let Ok(event) = parse_line(line) else {
            malformed += 1;
            continue;
        };
        events += 1;
        // add each event to by_kind BTreeMap (create key first time or increment counter)
        by_kind
            .entry(event.kind.name())
            .and_modify(|count| *count += 1)
            .or_insert(1);
        // keep track of tick values to set first_tick and last_tick
        let current_tick = event.tick;
        if first_tick.is_none_or(|tick| tick > current_tick) {
            first_tick = Some(current_tick);
        }
        if last_tick.is_none_or(|tick| tick < current_tick) {
            last_tick = Some(current_tick);
        }
    }
    // build respose
    Summary {
        lines: events + malformed,
        events,
        malformed,
        by_kind,
        first_tick,
        last_tick,
    }
}
