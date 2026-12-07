# 01 · First Contact

> *Your first morning on the Aethermoor Trust & Safety team. Before anyone hands you
> theories, they hand you raw server logs: twelve shards, thousands of lines each,
> and nobody has a parser that doesn't fall over on the garbage lines. Build one.*

**Estimated time:** 2–4 hours · **Crates allowed:** none (std only)

## Learning goals

- Get comfortable with the toolchain: `rustup`, `cargo`, `clippy`, `rustfmt`, `cargo doc`
- Model data with `struct` and `enum` (enums that carry data, not just C-style tags)
- Exhaustive `match`, `if let`, `let ... else`
- Error handling with `Result<T, E>` and the `?` operator, plus a hand-written error type
  (`Display` + `std::error::Error`)
- Work with `&str` vs `String`, `split_once`, `strip_prefix`, `str::parse::<T>()`
- Use collections (`BTreeMap`) and `Option` combinators
- Write unit tests next to your code (`#[cfg(test)]`) and run integration tests

## Part A · Toolchain tour (30 min)

1. Install Rust with [rustup](https://rustup.rs) and check `cargo --version`.
2. Set up your editor with **rust-analyzer** (VS Code / Cursor: the `rust-analyzer`
   extension). Inlay type hints help a lot while learning.
3. In a scratch folder outside the repo, run `cargo new hello && cd hello && cargo run`.
   Look at `Cargo.toml` and `src/main.rs`, then delete the scratch folder.
4. In `solution/`, run each of these and read what it does:
   `cargo build`, `cargo test` (expect failures 🙂), `cargo clippy`, `cargo fmt`,
   `cargo doc --open`.

## Part B · The parser

Read [`docs/LOG_FORMAT.md`](../../docs/LOG_FORMAT.md) first. Then implement everything
marked `todo!()` in `solution/src/lib.rs`:

1. **`EventKind::name`**: map each variant to its log name.
2. **`ParseError`'s `Display`**: messages a GM would understand. Mention the field or
   token involved.
3. **`parse_line`**: the core of this exercise. Handle the header, the event kind,
   `key=value` fields in any order, quoted values with spaces, unknown extra fields,
   and every error case in the `ParseError` docs.
4. **`summarize`**: parse a whole file into a `Summary`. Bad lines are counted, never
   fatal.
5. **`main.rs`**: a tiny binary that prints the summary for one log file:

   ```bash
   cargo run -- ../../../data/shards/shard-04.log
   ```

Add your own unit tests for the tricky bits (the tokenizer, for example) in a
`#[cfg(test)] mod tests` block. The review will look for them.

## Done when

- [ ] `cargo test` passes (all of `tests/acceptance.rs`)
- [ ] `cargo clippy` shows no warnings
- [ ] `cargo run -- <shard log>` prints a readable summary and exits with code 1 (not a
      panic) for a missing file
- [ ] No `unwrap()` / `expect()` on anything that comes from the log data

## 🔎 The case

Run your binary on all twelve shards
(`for f in ../../../data/shards/*.log; do cargo run -q -- $f; done`).
Compare `HANDOFF` counts between shards. Write down anything that looks odd. You'll come
back to it.

## Stretch goals

- Make `parse_line` avoid allocating for fields it doesn't need (exercise 02 goes deep here).
- Implement `std::str::FromStr` for `Event`, so `"tick=...".parse::<Event>()` works.
- Add a `--kind TRADE` filter to `main.rs` without any crates (you'll appreciate `clap` in 04).

## Rust concepts you'll meet

| Concept | Where to read |
|---|---|
| Enums with data, `match` | [The Book ch. 6](https://doc.rust-lang.org/book/ch06-00-enums.html) |
| `Result`, `?`, custom errors | [The Book ch. 9](https://doc.rust-lang.org/book/ch09-00-error-handling.html) |
| `String` vs `&str` | [The Book ch. 8.2](https://doc.rust-lang.org/book/ch08-02-strings.html) |
| Tests | [The Book ch. 11](https://doc.rust-lang.org/book/ch11-00-testing.html) |
| Generic `parse::<T>()` helper | [`str::parse`](https://doc.rust-lang.org/std/primitive.str.html#method.parse) |

<details>
<summary>💡 Hints (open only if stuck)</summary>

- Quoted values make naive `split_whitespace()` wrong. Write a small tokenizer that
  returns `Vec<&str>` slices of the original line. Once you have tokens, the rest is easy.
- A helper like `fn number<T: FromStr>(field: &'static str, value: &str) -> Result<T, ParseError>`
  removes a lot of repetition. `"300".parse::<u8>()` fails, which is exactly what the
  tests want.
- For required fields, collect `(key, value)` pairs first, then look each field up by
  name. That handles "any order" and "ignore unknown fields" in one go.

</details>
