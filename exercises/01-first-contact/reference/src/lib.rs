//! Shardwatch, exercise 01: turn raw Aethermoor log lines into typed events.
//!
//! The types below are the contract the acceptance tests use. Implement every
//! `todo!()`. You may add private helpers, modules and your own unit tests freely.

use std::collections::BTreeMap;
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
            Self::Login { .. } => "LOGIN",
            Self::Logout { .. } => "LOGOUT",
            Self::Zone { .. } => "ZONE",
            Self::Kill { .. } => "KILL",
            Self::Loot { .. } => "LOOT",
            Self::VendorSell { .. } => "VENDOR_SELL",
            Self::VendorBuy { .. } => "VENDOR_BUY",
            Self::Craft { .. } => "CRAFT",
            Self::Trade { .. } => "TRADE",
            Self::Handoff { .. } => "HANDOFF",
            Self::Chat { .. } => "CHAT",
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
            Self::Empty => write!(f, "empty line"),
            Self::MissingField(field) => write!(f, "missing required field `{field}`"),
            Self::InvalidNumber { field, value } => {
                write!(f, "field `{field}` should be a number, got {value:?}")
            }
            Self::MissingKind => write!(f, "no event kind after the header"),
            Self::UnknownKind(kind) => write!(f, "unknown event kind {kind:?}"),
            Self::BadToken(token) => write!(f, "expected `key=value`, got {token:?}"),
            Self::UnterminatedQuote => write!(f, "quoted value is never closed"),
        }
    }
}

impl std::error::Error for ParseError {}

/// Parse a single log line.
pub fn parse_line(line: &str) -> Result<Event, ParseError> {
    let line = line.trim();
    if line.is_empty() {
        return Err(ParseError::Empty);
    }

    let tokens = tokenize(line)?;
    let mut tokens = tokens.into_iter();

    let tick = header_field(tokens.next(), "tick")?;
    let shard = header_field(tokens.next(), "shard")?;
    let seq = header_field(tokens.next(), "seq")?;
    let kind = tokens.next().ok_or(ParseError::MissingKind)?;
    let fields = Fields::new(tokens)?;

    Ok(Event {
        tick,
        shard,
        seq,
        kind: parse_kind(kind, &fields)?,
    })
}

/// Split a line into whitespace-separated tokens, keeping `key="quoted value"` together.
/// Tokens borrow from `line`, so nothing is allocated except the `Vec`.
fn tokenize(line: &str) -> Result<Vec<&str>, ParseError> {
    let mut tokens = Vec::new();
    let mut rest = line.trim_start();

    while !rest.is_empty() {
        // A token ends at the first whitespace that isn't inside quotes.
        let mut in_quotes = false;
        let end = rest
            .char_indices()
            .find(|&(_, c)| {
                if c == '"' {
                    in_quotes = !in_quotes;
                }
                c.is_whitespace() && !in_quotes
            })
            .map_or(rest.len(), |(i, _)| i);

        if in_quotes {
            return Err(ParseError::UnterminatedQuote);
        }
        tokens.push(&rest[..end]);
        rest = rest[end..].trim_start();
    }
    Ok(tokens)
}

/// Parse one header token, which must look like `name=<number>`.
fn header_field<T: FromStr>(token: Option<&str>, name: &'static str) -> Result<T, ParseError> {
    let value = token
        .and_then(|t| t.strip_prefix(name))
        .and_then(|t| t.strip_prefix('='))
        .ok_or(ParseError::MissingField(name))?;
    number(name, value)
}

/// Parse `value` as any number type, reporting `field` on failure.
fn number<T: FromStr>(field: &'static str, value: &str) -> Result<T, ParseError> {
    value.parse().map_err(|_| ParseError::InvalidNumber {
        field,
        value: value.to_string(),
    })
}

/// The `key=value` body of a line. Unknown keys are kept but never looked up.
struct Fields<'a>(Vec<(&'a str, &'a str)>);

impl<'a> Fields<'a> {
    fn new(tokens: impl Iterator<Item = &'a str>) -> Result<Self, ParseError> {
        tokens
            .map(|token| {
                let (key, value) = token
                    .split_once('=')
                    .ok_or_else(|| ParseError::BadToken(token.to_string()))?;
                Ok((key, unquote(value)))
            })
            .collect::<Result<_, _>>()
            .map(Fields)
    }

    /// The raw value of a required field. If a key appears twice, the first one wins.
    fn get(&self, name: &'static str) -> Result<&'a str, ParseError> {
        self.0
            .iter()
            .find(|(key, _)| *key == name)
            .map(|&(_, value)| value)
            .ok_or(ParseError::MissingField(name))
    }

    /// A required text field, as an owned `String` for the event.
    fn text(&self, name: &'static str) -> Result<String, ParseError> {
        self.get(name).map(str::to_string)
    }

    /// A required numeric field.
    fn num<T: FromStr>(&self, name: &'static str) -> Result<T, ParseError> {
        number(name, self.get(name)?)
    }
}

fn unquote(value: &str) -> &str {
    value
        .strip_prefix('"')
        .and_then(|v| v.strip_suffix('"'))
        .unwrap_or(value)
}

fn parse_kind(kind: &str, f: &Fields) -> Result<EventKind, ParseError> {
    Ok(match kind {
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
    })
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
    let mut summary = Summary::default();
    for line in input.lines() {
        summary.lines += 1;
        let Ok(event) = parse_line(line) else {
            summary.malformed += 1;
            continue;
        };
        summary.events += 1;
        *summary.by_kind.entry(event.kind.name()).or_default() += 1;
        // Don't rely on the file being sorted: take the real min and max.
        summary.first_tick = Some(summary.first_tick.map_or(event.tick, |t| t.min(event.tick)));
        summary.last_tick = Some(summary.last_tick.map_or(event.tick, |t| t.max(event.tick)));
    }
    summary
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokenizer_keeps_quoted_values_together() {
        let tokens = tokenize(r#"a=1  msg="hello   world" b=2"#).unwrap();
        assert_eq!(tokens, ["a=1", r#"msg="hello   world""#, "b=2"]);
    }

    #[test]
    fn tokenizer_rejects_unterminated_quote() {
        assert_eq!(
            tokenize(r#"a=1 msg="oops b=2"#),
            Err(ParseError::UnterminatedQuote)
        );
    }

    #[test]
    fn tokenizer_handles_empty_quotes_and_trailing_space() {
        assert_eq!(tokenize(r#"msg="" a=1   "#).unwrap(), [r#"msg="""#, "a=1"]);
    }

    #[test]
    fn unquote_only_strips_matching_quotes() {
        assert_eq!(unquote(r#""hi there""#), "hi there");
        assert_eq!(unquote("plain"), "plain");
        assert_eq!(unquote(r#"""#), r#"""#);
    }

    #[test]
    fn header_needs_exact_key() {
        // `ticks=5` must not be accepted as `tick`.
        assert_eq!(
            parse_line("ticks=5 shard=0 seq=1 LOGOUT player=A"),
            Err(ParseError::MissingField("tick"))
        );
    }

    #[test]
    fn number_overflow_is_invalid() {
        let err = number::<u32>("qty", "4294967296").unwrap_err();
        assert_eq!(
            err,
            ParseError::InvalidNumber {
                field: "qty",
                value: "4294967296".into()
            }
        );
    }

    #[test]
    fn display_mentions_the_token() {
        assert!(
            ParseError::BadToken("oops".into())
                .to_string()
                .contains("oops")
        );
    }
}
