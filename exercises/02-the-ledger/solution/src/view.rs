//! Zero-copy views over raw log text.
//!
//! The ledger is fine for one shard, but the live servers produce millions of lines.
//! Allocating a `String` for every field of every line is wasteful when you only want
//! to count things. A `RawEvent<'a>` *borrows* from the line it was parsed from: every
//! `&'a str` inside it points into the original text. No allocations per field.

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
        let _ = line;
        todo!()
    }

    /// The value of `key`, borrowed from the original line.
    pub fn get(&self, key: &str) -> Option<&'a str> {
        let _ = key;
        todo!()
    }

    /// Every player this event involves: `player=` for most kinds, `from=` and `to=`
    /// for `TRADE` (in that order).
    pub fn players(&self) -> Vec<&'a str> {
        todo!()
    }
}

/// Count how many events each player is involved in across `input` (one line per event,
/// malformed lines skipped). Returns the top `n` as `(name, count)`, count descending,
/// ties by name ascending.
///
/// The returned names must borrow from `input`: no `String` allocation per player.
pub fn busiest_players(input: &str, n: usize) -> Vec<(&str, usize)> {
    let _ = (input, n);
    todo!()
}
