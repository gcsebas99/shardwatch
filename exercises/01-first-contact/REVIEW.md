# Review · 01 First Contact

**Branch:** solve/01-first-contact @ 7f7a066 · **Tests:** 15/15 passing · **Clippy:** 0 warnings · **Date:** 2026-12-10

## Verdict

A solid, working first Rust program. Every acceptance test passes, clippy is clean, nothing
panics on log data, and the structure (tokenize → header → fields → build kind) matches the
reference almost step by step. The most important thing to improve is **ownership**: the
parser copies every token into an owned `String`, twice, where borrowed `&str` slices of the
input would do. That idea is the core of exercise 02, so it's worth getting comfortable with
now. A second gap: the README asks for your own unit tests, and there aren't any.

## Scorecard

| Area | | Notes |
|---|---|---|
| Correctness | ✅ | All tests pass. The tokenizer is more lenient than the format allows (see below) |
| Idiomatic Rust | ✅ | Good use of `let … else`, `?`, `ok_or`, generic `FromStr` helpers, `is_none_or` |
| Ownership & types | ⚠️ | `Vec<String>` + `HashMap<String, String>` copy every token, plus a `format!` per header field |
| Error handling | ✅ | No `unwrap` on log data; good messages; `main` exits 1 and 2 correctly |
| Design & readability | ⚠️ | Clear flow, but no unit tests (the README asks for them); `main.rs` checks the arg twice |
| Performance | n/a | Fast enough here; the allocations above are the only thing that would matter at scale |

## What you did well

- **Generic number helpers.** `parse_header_number<T: FromStr>` and `required_number<T: FromStr>`
  (`solution/src/lib.rs:279`, `:314`) let the type system choose `u8`/`u32`/`u64` from the
  struct field, so `shard=300` fails as a `u8` with no extra code. That's exactly the right idea.
- **`let … else` used well**, in `parse_header_number` (`:280`), `parse_fields` (`:294`), and
  `summarize` (`:351`), where `let Ok(event) = parse_line(line) else { … continue }` reads very nicely.
- **`Option::is_none_or`** for min/max ticks (`:363`) is a modern std API (Rust 1.82) and makes
  the intent clear. It also doesn't assume the file is sorted, which is the safer choice.
- **`std::mem::take`** in the tokenizer (`:259`) moves the buffer out without cloning. Good instinct.
- **Exhaustive `match` with `{ .. }`** in `name()` and a `match` returning the `EventKind`
  directly, with `return Err(...)` only in the fallback arm. That's the same shape as the reference.
- **Display messages** mention the field and value, as the spec asks.

## What to improve

### 1. Borrow from the line instead of copying it

**What:** `tokenize` builds a new `String` per token, and `parse_fields` then copies each key and
value again into a `HashMap<String, String>`. **Why it matters:** in Rust, borrowing is the
default and owning is a choice. A `&str` slice is just a pointer and a length into `line`, so
nothing gets copied. The only `String`s you really need are the ones stored in the `Event`.
The compiler checks that the slices don't outlive `line`, which is what lifetimes are for
(more in exercise 02).

```rust
// yours (lib.rs:247, :290)
fn tokenize(line: &str) -> Result<Vec<String>, ParseError>
fn parse_fields(tokens: &[String]) -> Result<HashMap<String, String>, ParseError>

// reference: tokens are slices of `line`
fn tokenize(line: &str) -> Result<Vec<&str>, ParseError>
struct Fields<'a>(Vec<(&'a str, &'a str)>);   // borrowed key/value pairs
fn text(&self, name: &'static str) -> Result<String, ParseError> {
    self.get(name).map(str::to_string)          // the one allocation, at the end
}
```

The same applies to the header: `token.strip_prefix(&format!("{field}="))` (`:280`) allocates
a `String` just to compare a prefix. Chaining two strips avoids it:
`token.strip_prefix(name).and_then(|t| t.strip_prefix('='))`.

### 2. Write the unit tests the README asks for

**What:** there's no `#[cfg(test)] mod tests` in `lib.rs`. **Why it matters:** the acceptance
tests only check results from `parse_line`. Your private helpers, the tokenizer especially,
can only be tested directly from inside the crate, and that's where the edge cases are (next
item). The reference has seven small tests, for example:

```rust
#[test]
fn tokenizer_keeps_quoted_values_together() {
    let tokens = tokenize(r#"a=1  msg="hello   world" b=2"#).unwrap();
    assert_eq!(tokens, ["a=1", r#"msg="hello   world""#, "b=2"]);
}
```

(Using `unwrap()` in tests is fine: a panic there *is* the failure report.)

### 3. The tokenizer drops quotes wherever they appear

**What:** every `"` toggles quote mode and is thrown away, whatever its position. So input that
should be malformed gets quietly accepted. Results from running both parsers:

| Input (after the header) | Yours | Reference |
|---|---|---|
| `tick="5" …` | `Ok`, tick = 5 | `InvalidNumber { tick, "\"5\"" }` |
| `LOGOUT pla"yer"=A` | `Ok`, player = A | `MissingField("player")` |
| `LOGOUT player=A ""` | `Ok` (token vanishes) | `BadToken("\"\"")` |
| `CHAT … msg=a"b c"d` | msg = `ab cd` | msg = `a"b c"d` (kept raw) |

**Why it matters:** for a fraud investigation, a parser that "repairs" bad lines hides
evidence. The format only allows a quoted *value*, so the reference uses quotes only to decide
where a token ends, then strips them in one place (`unquote`) when the whole value is
`"…"`. All of this passes the tests, so treat it as a robustness point.

### 4. `main.rs`: one `let … else`, and `ExitCode` instead of `process::exit`

**What:** `match first_arg` handles `None`, then `let Some(path) = first_arg else { return }`
(`solution/src/main.rs:20-28`) checks the same thing again, and that `else` can never run.
**Why it matters:** besides the duplication, `process::exit` ends the process immediately
without running destructors (`Drop`). Returning `ExitCode` from `main` lets everything clean
up normally.

```rust
fn main() -> ExitCode {
    let Some(path) = env::args().nth(1) else {
        eprintln!("usage: shardwatch <path-to-shard-log>");
        return ExitCode::from(2);
    };
    // ...
}
```

The output is also `{:#?}` (Debug formatting). It works, but Debug output is meant for
developers. See the reference for hand-formatted output with width specifiers
(`{kind:<12} {count:>6}`).

### 5. Small things

- `summarize` sets `lines: events + malformed` (`:372`). That's correct today, but `Summary.lines`
  is documented as "lines in the input", and the test `survives_the_real_data` checks exactly
  that `events + malformed == lines`. Counting lines separately keeps the check meaningful.
- `.entry(k).and_modify(|c| *c += 1).or_insert(1)` (`:357`) is fine. The common shorthand is
  `*map.entry(k).or_default() += 1`.
- `cargo fmt --check` still reports differences. **Note:** `cargo fmt` also reformats
  `../tests/acceptance.rs`, because `Cargo.toml` lists it as a `[[test]]` target. That's where
  your earlier test-file diff came from. Run `cargo fmt`, then
  `git restore ../tests/acceptance.rs`, or format only your files with
  `rustfmt --edition 2024 src/*.rs`.
- Typo: "respose" (`:370`). The numbered `// 1. Validate input` comments were useful while
  writing. Once the code reads clearly, they can go.

## Differences that are just style

- `EventKind::Login` vs `Self::Login` in `match` arms: both are fine. `Self` is shorter inside an `impl`.
- `HashMap` lookup vs a linear scan over a `Vec` of pairs: with ≤ 6 fields per line a `Vec` is
  simpler and usually faster, but a map is a perfectly reasonable choice.
- Duplicate keys: your `HashMap` keeps the **last** value, the reference keeps the **first**.
  The spec doesn't say which, so neither is wrong.
- Message style ("Missing field: `player`." vs "missing required field `player`"). Rust's
  convention is lowercase with no trailing period, so the message fits into larger error
  chains. One detail: `` `{value:?}` `` prints both backticks and quotes (`` `"lots"` ``). Pick one.

## Ambiguities I resolved

- **Error priority:** both versions tokenize the whole line first, so an unterminated quote wins
  over a bad header. The tests don't distinguish.
- **Leading `+`:** `"+5".parse::<u64>()` succeeds in std, so both versions accept `tick=+5`. A
  stricter parser would reject it. Left as is.
- **Blindness:** I had already seen parts of your `name()`, `Display` and `main.rs` while
  helping you earlier, so the reference wasn't fully blind for those three parts. The parser
  itself was written without looking.

## Concepts to revisit

- Borrowing and slices: [The Book ch. 4.2–4.3](https://rust-book.cs.brown.edu/ch04-02-references-and-borrowing.html)
- `String` vs `&str`: [The Book ch. 8.2](https://doc.rust-lang.org/book/ch08-02-strings.html)
- Unit tests and `#[cfg(test)]`: [The Book ch. 11.3](https://doc.rust-lang.org/book/ch11-03-test-organization.html)
- `ExitCode`: [std docs](https://doc.rust-lang.org/std/process/struct.ExitCode.html), and why
  [`process::exit` skips destructors](https://doc.rust-lang.org/std/process/fn.exit.html)
- [`HashMap::entry`](https://doc.rust-lang.org/std/collections/hash_map/enum.Entry.html#method.or_default)

## Questions to answer for yourself

- Why does `tokenize` returning `Vec<&str>` compile without any lifetime annotation? What
  is the compiler assuming about where those slices point?
- What happens if a `&str` token could outlive the `line` it came from? Why does
  `Event` hold `String` and not `&str`?
- Why does `"300".parse::<u8>()` fail without you writing any range check?
- Why is `unwrap()` fine in a test but not on log data?

## Follow-up challenges

1. **Zero-copy tokenizer (≤ 45 min).** Change `tokenize` to return `Vec<&str>` and
   `parse_fields` to hold `&str` pairs. Let the compiler errors guide you, and keep
   the acceptance tests green.
2. **Test the tricky bits (≤ 30 min).** Add a `#[cfg(test)] mod tests` with at least the four
   inputs from the table in item 3, and decide what *should* happen for each.
3. **Stretch from the README (≤ 30 min).** Implement `FromStr for Event` by delegating to
   `parse_line`, so `"tick=…".parse::<Event>()` works.
