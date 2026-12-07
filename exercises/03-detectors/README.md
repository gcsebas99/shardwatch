# 03 · Detectors

> *The ledger tells you who's rich. It doesn't tell you who's cheating. The team has a
> whiteboard full of patterns that smell like gold selling: big single trades, one player
> paying dozens of strangers, accounts that get rich without ever swinging a sword. Turn
> the whiteboard into code that's easy to extend, because next week there'll be a fifth
> pattern.*

**Estimated time:** 3–5 hours · **Crates allowed:** `thiserror`

## Learning goals

- Define and implement **traits**, including a default method (`finish`)
- **Trait objects** (`Box<dyn Detector>`) vs generics (`fn top_n_by<T, K, F>`): when to
  use which, and what each costs
- Closures as parameters (`F: Fn(&T) -> K`) and trait bounds / `where` clauses
- Iterator adapters: `filter_map`, `flat_map`, `fold`, `collect` into maps
- Stateful streaming logic with `HashMap<String, VecDeque<...>>`
- Ergonomic error types with **`thiserror`** (compare it with the hand-written one from 01)
- `let ... else` for early returns on enum variants

## Tasks

`src/events.rs` is known-good again.

1. **`detect.rs`**: implement `Detector` for `LargeTrade`, `FanOut`, `Velocity` and
   `Hoarder`. The doc comments are the spec. Read the window rules carefully, because the
   tests check the boundaries (`>=` vs `>`). Then implement `run_all`.
2. **`config.rs`**: `parse_detector` turns `"fan_out:recipients=5,window=60"` into a
   `Box<dyn Detector>`. Write real `#[error("...")]` messages for `ConfigError` and
   implement `default_detectors`.
3. **`util.rs`**: `top_n_by` (generic, stable, borrowing) and `alerts_by_player`.
4. **`main.rs`**: run the default detectors over all shards and print the most-alerted
   players:

   ```bash
   cargo run --release -- ../../../data/shards/*.log
   ```

## Done when

- [ ] `cargo test` passes and `cargo clippy` is clean
- [ ] Adding a fifth detector would only need: a new struct + `impl Detector` + one line
      in `parse_detector`. Nothing else changes
- [ ] No `unwrap()` in `config.rs`. Every bad spec becomes a `ConfigError`

## 🔎 The case

Look at your top 10. Some names are **red herrings**: a legitimate high-volume merchant
will light up `large_trade` and `velocity`, and that's normal for big traders. Which names
trip `fan_out` over and over? Who keeps sending *them* big trades? Write it down. You now
have suspects, but suspects aren't proof. Where is the gold actually *coming from*?

## Stretch goals

- Add a `TradeRing` detector: gold that goes A → B → C → A within a window.
- Make `run_all` generic over the input: `I: IntoIterator<Item = &'a Event>`.
- Write a `Detector` blanket impl so a closure `FnMut(&Event) -> Vec<Alert>` can be used
  as a detector. (Hint: you'll need a wrapper struct for `name()`.)

## Rust concepts you'll meet

| Concept | Where to read |
|---|---|
| Traits, default methods | [The Book ch. 10.2](https://doc.rust-lang.org/book/ch10-02-traits.html) |
| Trait objects | [The Book ch. 18.2](https://doc.rust-lang.org/book/ch18-02-trait-objects.html) |
| Closures, `Fn` traits | [The Book ch. 13.1](https://doc.rust-lang.org/book/ch13-01-closures.html) |
| Iterators | [The Book ch. 13.2](https://doc.rust-lang.org/book/ch13-02-iterators.html) |
| `thiserror` | [docs.rs/thiserror](https://docs.rs/thiserror) |

<details>
<summary>💡 Hints (open only if stuck)</summary>

- `let EventKind::Trade { from, to, gold, .. } = &event.kind else { return Vec::new() };`
  keeps detectors flat and readable.
- Sliding windows: `while deque.front().is_some_and(|(t0, _)| now - t0 >= window) { deque.pop_front(); }`
- `top_n_by` stays stable if you use a stable sort (`sort_by_key` is stable;
  `sort_unstable_by_key` isn't). `std::cmp::Reverse` flips the order without a custom
  comparator.
- Sorting alerts by several keys: compare tuples, e.g. `(a.tick, a.detector, &a.player)`.

</details>
