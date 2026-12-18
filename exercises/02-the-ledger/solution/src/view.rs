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
    fn tokenize(line: &'a str) -> Option<Vec<&'a str>> {
        let mut tokens: Vec<&'a str> = Vec::new();
        let mut token_start: Option<usize> = None;
        let mut in_quotes = false;
        for (index, ch) in line.char_indices() {
            match ch {
                '"' => {
                    in_quotes = !in_quotes;

                    // Include the quote in the token's starting boundary.
                    if token_start.is_none() {
                        token_start = Some(index);
                    }
                }

                c if c.is_whitespace() && !in_quotes => {
                    if let Some(start) = token_start.take() {
                        tokens.push(&line[start..index]);
                    }
                }

                _ => {
                    if token_start.is_none() {
                        token_start = Some(index);
                    }
                }
            }
        }
        if in_quotes {
            return None;
        }

        if let Some(start) = token_start {
            tokens.push(&line[start..]);
        }

        Some(tokens)
    }

    fn parse_header_number<T: FromStr>(token: &str, prefix: &str) -> Option<T> {
        token.strip_prefix(prefix)?.parse().ok()
    }

    fn parse_fields(tokens: &[&'a str]) -> Option<Vec<(&'a str, &'a str)>> {
        let mut fields = Vec::with_capacity(tokens.len());
        for &token in tokens {
            let (key, raw_value) = token.split_once('=')?;
            let value = if let Some(quoted) = raw_value.strip_prefix('"') {
                quoted.strip_suffix('"')?
            } else {
                if raw_value.contains('"') {
                    return None;
                }
                raw_value
            };
            fields.push((key, value));
        }
        Some(fields)
    }

    /// Parse the header and split the fields. Returns `None` for anything malformed
    /// (same rules as `parse_line`, but the kind is not validated and no field is
    /// required).
    pub fn parse(line: &'a str) -> Option<RawEvent<'a>> {
        // 1. Validate input
        if line.trim().is_empty() {
            return None;
        }
        // 2. Tokenize
        let tokens = Self::tokenize(line)?;

        // 3. Parse header
        let tick_token = *tokens.first()?;
        let shard_token = *tokens.get(1)?;
        let seq_token = *tokens.get(2)?;
        let tick = Self::parse_header_number::<u64>(tick_token, "tick=")?;
        let shard = Self::parse_header_number::<u8>(shard_token, "shard=")?;
        let seq = Self::parse_header_number::<u64>(seq_token, "seq=")?;
        // 4. Identify event kind
        let kind = *tokens.get(3)?;

        let fields = Self::parse_fields(tokens.get(4..)?)?;

        Some(RawEvent {
            tick,
            shard,
            seq,
            kind,
            fields,
        })
    }

    /// The value of `key`, borrowed from the original line.
    pub fn get(&self, key: &str) -> Option<&'a str> {
        self.fields
            .iter()
            .find(|(f_key, _)| *f_key == key)
            .map(|(_, value)| *value)
    }

    /// Every player this event involves: `player=` for most kinds, `from=` and `to=`
    /// for `TRADE` (in that order).
    pub fn players(&self) -> Vec<&'a str> {
        let mut players = Vec::with_capacity(2);
        match self.kind {
            "TRADE" => {
                players.extend(self.get("from"));
                players.extend(self.get("to"));
            }
            _ => {
                players.extend(self.get("player"));
            }
        }
        players
    }
}

/// Count how many events each player is involved in across `input` (one line per event,
/// malformed lines skipped). Returns the top `n` as `(name, count)`, count descending,
/// ties by name ascending.
///
/// The returned names must borrow from `input`: no `String` allocation per player.
pub fn busiest_players(input: &str, n: usize) -> Vec<(&str, usize)> {
    //create hashmap (name -> count)
    let mut players_appearances: HashMap<&str, usize> = HashMap::new();
    //split by lines
    for line in input.lines() {
        //create RawEvent
        let Some(event) = RawEvent::parse(line) else {
            continue;
        };
        //get players list -> for each
        for player in event.players() {
            // add to hash or increment
            *players_appearances.entry(player).or_insert(0) += 1;
        }
    }
    //convert to vec
    let mut players_appearances_vec: Vec<(&str, usize)> = players_appearances.into_iter().collect();
    //sort by count (desc) - sort ties by name (asc)
    players_appearances_vec.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    //truncate N top players
    players_appearances_vec.truncate(n);
    players_appearances_vec
}
