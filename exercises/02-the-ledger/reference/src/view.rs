//! Zero-copy views over raw log text.
//!
//! The ledger is fine for one shard, but the live servers produce millions of lines.
//! Allocating a `String` for every field of every line is wasteful when you only want
//! to count things. A `RawEvent<'a>` *borrows* from the line it was parsed from: every
//! `&'a str` inside it points into the original text. No allocations per field.

use std::collections::HashMap;
use std::str::FromStr;

/// A loosely parsed line whose string data borrows from the input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawEvent<'a> {
    pub tick: u64,
    pub shard: u8,
    pub seq: u64,
    pub kind: &'a str,
    /// `(key, value)` pairs in line order. Quoted values are stored without their quotes.
    pub fields: Vec<(&'a str, &'a str)>,
}

impl<'a> RawEvent<'a> {
    /// Parse the header and split the fields. Returns `None` for anything malformed
    /// (same rules as `parse_line`, but the kind is not validated and no field is
    /// required).
    pub fn parse(line: &'a str) -> Option<RawEvent<'a>> {
        // The tokenizer is shared with `parse_line`, so both agree on what a token is.
        let mut tokens = crate::events::tokenize(line).ok()?.into_iter();
        let tick = header(tokens.next()?, "tick")?;
        let shard = header(tokens.next()?, "shard")?;
        let seq = header(tokens.next()?, "seq")?;
        let kind = tokens.next()?;
        let fields = tokens
            .map(|token| {
                let (key, value) = token.split_once('=')?;
                Some((key, unquote(value)))
            })
            .collect::<Option<Vec<_>>>()?;
        Some(RawEvent {
            tick,
            shard,
            seq,
            kind,
            fields,
        })
    }

    /// The value of `key`, borrowed from the original line.
    ///
    /// The return type is `&'a str` (tied to the line), not `&str` tied to `&self`: the
    /// value can outlive this `RawEvent`.
    pub fn get(&self, key: &str) -> Option<&'a str> {
        // Last one wins, like `parse_line`.
        self.fields
            .iter()
            .rev()
            .find(|(k, _)| *k == key)
            .map(|&(_, v)| v)
    }

    /// Every player this event involves: `player=` for most kinds, `from=` and `to=`
    /// for `TRADE` (in that order).
    pub fn players(&self) -> Vec<&'a str> {
        let keys: &[&str] = if self.kind == "TRADE" {
            &["from", "to"]
        } else {
            &["player"]
        };
        keys.iter().filter_map(|key| self.get(key)).collect()
    }
}

/// Parse a header token like `tick=42`.
fn header<T: FromStr>(token: &str, key: &str) -> Option<T> {
    token.strip_prefix(key)?.strip_prefix('=')?.parse().ok()
}

fn unquote(value: &str) -> &str {
    value
        .strip_prefix('"')
        .and_then(|v| v.strip_suffix('"'))
        .unwrap_or(value)
}

/// Count how many events each player is involved in across `input` (one line per event,
/// malformed lines skipped). Returns the top `n` as `(name, count)`, count descending,
/// ties by name ascending.
///
/// The returned names must borrow from `input`: no `String` allocation per player.
pub fn busiest_players(input: &str, n: usize) -> Vec<(&str, usize)> {
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for raw in input.lines().filter_map(RawEvent::parse) {
        let mut players = raw.players();
        // A trade with yourself is one event for you, as in the ledger.
        players.dedup();
        for player in players {
            *counts.entry(player).or_default() += 1;
        }
    }

    let mut top: Vec<(&str, usize)> = counts.into_iter().collect();
    top.sort_unstable_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
    top.truncate(n);
    top
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn last_duplicate_key_wins_like_parse_line() {
        let raw = RawEvent::parse("tick=1 shard=0 seq=1 LOGOUT player=A player=B").unwrap();
        assert_eq!(raw.get("player"), Some("B"));
    }

    #[test]
    fn bad_body_token_rejects_the_line() {
        assert!(RawEvent::parse("tick=1 shard=0 seq=1 LOGOUT player=A oops").is_none());
    }

    #[test]
    fn self_trade_counts_once() {
        let text = "tick=1 shard=0 seq=1 TRADE id=1 from=A to=A gold=1\n";
        assert_eq!(busiest_players(text, 5), [("A", 1)]);
    }

    #[test]
    fn busiest_ties_are_sorted_by_name() {
        let text =
            "tick=1 shard=0 seq=1 LOGOUT player=Zed\ntick=1 shard=0 seq=2 LOGOUT player=Amy\n";
        assert_eq!(busiest_players(text, 5), [("Amy", 1), ("Zed", 1)]);
    }
}
