# Review · 02 The Ledger

**Branch:** solve/02-the-ledger @ de1aa67 · **Tests:** 15/15 passing · **Clippy:** 0 warnings · **Date:** 2026-12-17

## Verdict

This is a big step up from exercise 01. Your new tokenizer in `view.rs` returns borrowed
`&'a str` slices, which is the main point of the exercise. `TRADE` uses
`get_disjoint_mut`, validates before mutating, and stays atomic even when a credit
overflows. The tie-break and overflow issues from the earlier check are fixed. The most
important thing to improve now is **repetition in `apply`**: the same "look up a player or
return `UnknownPlayer`" block appears 9 times, and a small helper returning
`Result<&mut Player, _>` would remove it. Unit tests are still missing, as they were in 01.

## Scorecard

| Area | | Notes |
|---|---|---|
| Correctness | ✅ | All tests pass; no panics; atomic on every error path, including overflow |
| Idiomatic Rust | ✅ | `let … else`, or-patterns, `checked_*`, `get_disjoint_mut`, `extend(Option)` |
| Ownership & types | ✅ | Zero-copy `RawEvent`; borrowed `richest`/`in_zone`; one hidden clone pattern (`ok_or`) |
| Error handling | ✅ | New `GoldOverflow` variant; Display messages double-quote names |
| Design & readability | ⚠️ | Lookup boilerplate repeated 9×; no `#[cfg(test)]`; step-by-step comments |
| Performance | ✅ | Fine. `ok_or(...clone())` allocates on every KILL/TRADE (see below) |

## What you did well

- **Zero-copy tokenizer** (`solution/src/view.rs:23`). It tracks `token_start` with
  `char_indices` and pushes `&line[start..index]`. This is exactly the fix suggested in
  the exercise 01 review, done without help, and the lifetimes are right: `Vec<&'a str>` is tied to `line`.
- **Stricter than required** (`view.rs:70-77`). A stray `"` inside an unquoted value
  rejects the line, so the exercise 01 "quotes vanish" problem doesn't come back.
- **Atomic `TRADE`** (`ledger.rs:~205-230`). Both new balances are computed with
  `checked_sub`/`checked_add` before either player is written. Getting the order right here is what matters.
- **`get_disjoint_mut`** with an exhaustive `match` on `[Option; 2]` that reports *which*
  side is unknown. The `from == to` special case comes first, so the "keys overlap" panic can't happen.
- **`players.extend(self.get("from"))`** (`view.rs:129`). `Option` is an iterator of zero or
  one items, so this neatly skips missing fields.
- **Header parsing without allocation.** `strip_prefix("tick=")` with a literal, instead of
  the exercise 01 `format!`.
- **Every `.clone()` in `ledger.rs` can be justified**, which is what the Done-when list asks for (one exception
  below is about *when* they run, not *whether* they're needed).

## What to improve

### 1. Pull the repeated lookup into a helper

**What:** this block appears in 9 arms of `apply`:

```rust
// yours (ledger.rs:118, 128, 139, 158, 177, …)
let Some(existing_player) = self.players.get_mut(player) else {
    return Err(LedgerError::UnknownPlayer { player: player.clone(), tick: event.tick });
};
```

**Why it matters:** besides length, duplication like this is how bugs slip in. Change the
error once and you have to remember 9 places. In Rust, a method can return a
`&mut` borrow wrapped in a `Result`, and `?` then makes each arm one line:

```rust
// reference (ledger.rs)
fn known_mut(&mut self, name: &str, tick: u64) -> Result<&mut Player, LedgerError> {
    self.players.get_mut(name).ok_or_else(|| unknown(name, tick))
}
// …
EventKind::Logout { player } => {
    let p = self.known_mut(player, tick)?;
    p.online = false;
    p.touch(tick);
}
```

The reference does the same for arithmetic with `credited(p, amount, tick)` and
`debited(…)`, which only *read* the player. That also lets `VendorBuy | Craft { cost: amount, .. }`
share one arm, because or-patterns can rename fields.

### 2. `ok_or(expr)` builds the error even when nothing goes wrong

**What:** `ok_or` takes a ready-made value, so its argument is evaluated **before** the
call, on every event:

```rust
// yours (ledger.rs:149): runs player.clone() on EVERY kill, even with no overflow
.checked_add(*gold).ok_or(LedgerError::GoldOverflow { player: player.clone(), tick })?;

// lazy: the closure only runs on the error path
.checked_add(*gold).ok_or_else(|| LedgerError::GoldOverflow { player: player.clone(), tick })?;
```

**Why it matters:** this is a `String` allocation per `KILL`, `VENDOR_SELL` and `TRADE`.
That's the kind of hidden cost this exercise is about. Same at `:211` and `:220`. The general
rule: use `ok_or`/`unwrap_or` for cheap values and `ok_or_else`/`unwrap_or_else` for
anything that allocates or computes. (Clippy's pedantic `or_fun_call` lint catches this.)

### 3. Write the unit tests

There's still no `#[cfg(test)]` module. In this exercise the edge cases you fixed by hand
(overflow, tie order, atomic trade) are exactly what tests should pin down, because
the acceptance tests didn't catch any of them. The reference has 8 tests, for example:

```rust
#[test]
fn trade_into_a_full_purse_leaves_the_sender_untouched() {
    let mut l = ledger(&["… LOGIN player=A gold=5", "… LOGIN player=B gold=18446744073709551615"]);
    let err = apply(&mut l, "tick=2 shard=0 seq=3 TRADE id=1 from=A to=B gold=5");
    assert!(matches!(err, Err(LedgerError::GoldOverflow { .. })));
    assert_eq!(l.player("A").unwrap().gold, 5);
}
```

### 4. Smaller things

- **`total_gold`** still uses plain `+` (`ledger.rs`), so huge balances can panic in debug builds.
  The early `is_empty` return isn't needed either: a fold over nothing is `0`. The reference uses
  `.map(|p| p.gold).fold(0, u64::saturating_add)` and documents that it saturates.
- **`is_empty`**: `self.players.is_empty()` instead of `len() == 0`.
- **Display** prints ``Unknown player `"Ghost"` ``, with both backticks and quotes, because of `{player:?}`.
  Use `{player}`.
- **`GoldOverflow`** could carry `has`/`adds` like `InsufficientGold` does, so the message
  can show the numbers.
- **`main.rs`** still has the double argument check (`match` followed by `let … else { return }`) from exercise 01,
  and the "erros" typo.
- The `// 1. Validate input` style comments narrate *what* the code does. Keep comments for *why*.

## Differences that are just style

- **Your own tokenizer vs reusing `events::tokenize`.** It's private in `events.rs`, so writing a
  new one was reasonable. The reference made it `pub(crate)` (one word) so that both parsers
  share one definition of a token. Both are valid. Sharing means the two parsers can't drift apart.
- `sort_by` vs `sort_unstable_by`: with a full tie-break (name) the result is identical, and
  unstable sort is a little faster. `.then(x)` vs `.then_with(|| x)`: same result here.
- `record_event` as an associated fn (`Self::record_event(p, tick)`) vs a method
  (`p.touch(tick)`). The method reads better because the data it changes belongs to `Player`.
- `entry(...).or_insert(0)` vs `.or_default()`.

## Ambiguities I resolved

- **Overflow:** both of us added a `GoldOverflow` variant. Saturating silently would hide
  corrupted data. `total_gold` (signature returns `u64`) saturates in the reference.
- **Duplicate keys in `RawEvent::get`:** yours returns the **first** match, while `parse_line`
  (provided) keeps the **last**. `RawEvent`'s doc says "same rules as `parse_line`", so the
  reference uses `.rev()`. For `player=A player=B` your two parsers disagree (`A` vs `B`).
- **Self-trade in `busiest_players`:** yours counts `A` twice for `from=A to=A`, while the ledger
  counts it once. The reference `dedup`s so both agree. The spec doesn't say.
- **Blindness:** I had read your `ledger.rs` and `main.rs` during `/check-exercise` before
  writing the reference, so those two parts weren't fully blind. `view.rs` was.

## Concepts to revisit

- [`Option::ok_or` vs `ok_or_else`](https://doc.rust-lang.org/std/option/enum.Option.html#method.ok_or) (eager vs lazy evaluation)
- Returning borrows from methods: [The Book ch. 10.3, lifetime elision](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html#lifetime-elision)
- Visibility (`pub(crate)`): [The Book ch. 7.3](https://doc.rust-lang.org/book/ch07-03-paths-for-referring-to-an-item-in-the-module-tree.html)
- [Integer overflow](https://doc.rust-lang.org/book/ch03-02-data-types.html#integer-overflow) and the `checked_`/`saturating_` methods
- Unit tests: [The Book ch. 11.3](https://doc.rust-lang.org/book/ch11-03-test-organization.html)

## Questions to answer for yourself

- Justify each `.clone()` in `ledger.rs` in one sentence. Which ones run on the happy path?
- What exact compiler error do you get from two `get_mut` calls on the same map for `TRADE`,
  and what is it protecting you from?
- Why does `in_zone` need `'a` on **both** `&self` and `zone`? What breaks if `zone` gets its
  own shorter lifetime?
- Why can `RawEvent::get` return `&'a str` that outlives the `RawEvent` itself, and what would change if it returned `&str`?
- Why does `get_disjoint_mut` panic when the two keys are equal, and how does your code make that impossible?

## Follow-up challenges

1. **Helper refactor (≤ 45 min).** Add `known_mut` and turn `ok_or` into `ok_or_else`. `apply`
   should shrink noticeably and the tests should stay green.
2. **Tests that would have caught it (≤ 30 min).** Write unit tests for: tie order in
   `richest`, overflow on `KILL` and on the `TRADE` receiver, and duplicate keys in `RawEvent::get`.
3. **README stretch (≤ 1 h).** `Ledger::apply_all(&mut self, events: &[Event]) -> Vec<(usize, LedgerError)>`,
   then use it in `main.rs` instead of the manual loop.
