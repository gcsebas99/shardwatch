# 02 · The Ledger

> *Your parser works. Now the lead GM wants answers: who holds the gold, where are they,
> who's online? You'll build the world ledger, an in-memory replay of every event. Then
> the infra team pings you: "the live servers write millions of lines an hour, please
> don't allocate a String per field." Welcome to ownership.*

**Estimated time:** 3–5 hours · **Crates allowed:** none (std only)

## Learning goals

- Ownership and moves: when a value is moved, cloned or borrowed, and why the compiler cares
- Shared (`&T`) vs mutable (`&mut T`) borrows, and the "one writer XOR many readers" rule
- The classic fight: **two mutable borrows into the same `HashMap`** (a trade touches two
  players) and the idiomatic ways out of it
- Lifetimes in signatures: structs that hold references (`RawEvent<'a>`) and functions
  that return borrowed data (`busiest_players`)
- Returning iterators (`impl Iterator<Item = &Player>`) instead of collecting
- Making a mutation atomic: validate everything first, then mutate

## Tasks

`src/events.rs` is the known-good parser from exercise 01. Your work is in two modules.

### 1. `ledger.rs`: the world ledger

Implement every `todo!()` in `Ledger` following the rules table in the doc comment.
The hard parts are on purpose:

- **`TRADE`** needs `&mut` access to two players at once. Try the obvious way first and
  read the compiler error carefully. It's one of the most educational errors in Rust.
- **Atomicity**: when `apply` returns `Err`, nothing may have changed. Not even
  `event_count`.
- **`richest`** must return references into the ledger, not clones (a test checks the
  pointers).
- **`in_zone`** returns a lazy iterator. Note the `'a` lifetimes in its signature and
  think about why both `&self` and `zone` need them.

### 2. `view.rs`: zero-copy views

`RawEvent<'a>` is a looser, allocation-free cousin of `Event`. Every `&'a str` inside it
must point into the original line (tests verify this by comparing pointers).
`busiest_players` returns `&str` names that borrow from the whole input text.

### 3. `main.rs`

Replay one shard and print players, total gold, the richest, who's online and the
busiest (see the TODO). Run it with `--release` and compare against a debug build:

```bash
cargo run --release -- ../../../data/shards/shard-04.log
```

## Done when

- [ ] `cargo test` passes
- [ ] `cargo clippy` is clean
- [ ] No `.clone()` used only to "make the borrow checker happy". Every clone in your
      code should be one you can justify in one sentence (the review will ask)
- [ ] `ledger.apply` never panics, whatever event you feed it

## 🔎 The case

Run `main.rs` on every shard and compare the **richest** lists. Does any name show up
near the top on several different shards? Note it down.

Then think about the totals. A single-shard ledger keeps players who have since left
that shard, still holding their last balance. Why does that make "total gold" per shard
misleading, and what would you need to see the *real* economy? (Exercise 05 answers this.)

## Stretch goals

- Write `Ledger::apply_all(&mut self, events: &[Event]) -> Vec<(usize, LedgerError)>` that
  keeps going after errors and reports their index.
- Make `RawEvent::parse` allocation-free too: replace `Vec<(&str, &str)>` with a
  fixed-size array or a lazy iterator over the fields. Is it worth it? Measure.
- Implement `IntoIterator for &Ledger` so `for player in &ledger { ... }` works.

## Rust concepts you'll meet

| Concept | Where to read |
|---|---|
| Ownership, borrowing | [The Book ch. 4](https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html) |
| Lifetimes | [The Book ch. 10.3](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html) |
| `HashMap` entry API | [`HashMap::entry`](https://doc.rust-lang.org/std/collections/struct.HashMap.html#method.entry) |
| Two `&mut` into one map | [`HashMap::get_disjoint_mut`](https://doc.rust-lang.org/std/collections/struct.HashMap.html#method.get_disjoint_mut) |
| Returning iterators | [Rust by Example: `impl Trait`](https://doc.rust-lang.org/rust-by-example/trait/impl_trait.html) |

<details>
<summary>💡 Hints (open only if stuck)</summary>

- For the trade, there are at least three valid approaches: (a) read what you need with
  shared borrows, validate, then do two separate `get_mut` calls one after the other;
  (b) `get_disjoint_mut`; (c) temporarily `remove` one player and re-insert it. Think
  about which one keeps the "unchanged on error" promise most easily.
- `match &event.kind { EventKind::Login { player, gold } | EventKind::Handoff { player, gold, .. } => ... }`.
  Or-patterns can bind the same names in several variants.
- In `RawEvent::parse`, if you write your tokenizer as an `Iterator` over `&'a str`,
  lifetimes mostly take care of themselves.

</details>
