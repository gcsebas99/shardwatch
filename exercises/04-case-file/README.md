# 04 · Case File

> *Investigators are tired of asking you to run scripts. They want a real tool:
> `shardwatch player Brimir data/shards/*.log`, JSON output they can pipe into other
> tools, and proper error messages. Ship it as a single binary they can drop on any GM
> workstation, no runtime required.*

**Estimated time:** 3–4 hours · **Crates allowed:** `clap`, `serde`, `serde_json`, `anyhow` (+ `thiserror` from before)

## Learning goals

- Build a real CLI with **`clap`**'s derive API: subcommands, repeatable flags, enums as
  values (`ValueEnum`), global flags, custom value validation
- **`serde`**: derive `Serialize`, shape JSON output, borrow in serialized structs
  (`AlertRow<'a>`)
- **`anyhow`** for application errors: `Context` / `with_context`, `{:#}` error chains,
  and when to use it instead of `thiserror` (application vs library)
- Exit codes and stdout/stderr discipline (`std::process::ExitCode`)
- Reading from files **or** stdin behind one function
- `impl Display` for human output alongside JSON
- Integration testing a binary end-to-end (`assert_cmd`)
- Release builds and `cargo install --path .`

## The contract

The library (`src/lib.rs`) contains known-good code from exercises 01–03. You write the
binary. The tests run it as a black box, so this contract is the spec:

```text
shardwatch summary <FILES>...                         [--format text|json]
shardwatch player  <NAME> <FILES>...                  [--format text|json]
shardwatch alerts  <FILES>... [--detector SPEC]...
                              [--player NAME]
                              [--min-severity low|medium|high]
                              [--format text|json]
```

- `FILES`: one or more shard logs; `-` means stdin. Events from all files are merged and
  sorted by `(tick, shard, seq)` before anything else happens.
- `--format` defaults to `text`. Text output is yours to design; JSON must match exactly.
- **Exit codes:** `0` OK · `1` runtime error (unreadable file, unknown player), message
  on stderr starting with `error:` · `2` usage error (clap's default), including an
  invalid `--detector` spec.

### `summary --format json`

```json
{
  "files": [{"path": "a.log", "lines": 8, "events": 7, "malformed": 1}],
  "lines": 13, "events": 12, "malformed": 1,
  "by_kind": {"CHAT": 1, "TRADE": 4},
  "first_tick": 1, "last_tick": 11,
  "players": 3
}
```

`path` is the argument exactly as given. `players` is the number of distinct players in
a ledger replayed over the merged events.

### `player <NAME> --format json`

```json
{
  "name": "Brimir", "gold": 2000, "online": true, "zone": null,
  "event_count": 6, "handoffs": 1,
  "starting_gold": 5000, "gold_earned": 0, "gold_spent": 0,
  "trades_sent": 2, "gold_sent": 3100, "trades_received": 1, "gold_received": 100,
  "top_partners": [{"name": "Calwyn", "trades": 2}, {"name": "Orsa", "trades": 1}]
}
```

- `gold`, `online`, `zone`, `event_count`: from the `Ledger` after replaying all events
  (ledger errors are ignored)
- `starting_gold`: gold value of the player's first `LOGIN` or `HANDOFF`
- `gold_earned`: `KILL` + `VENDOR_SELL` · `gold_spent`: `VENDOR_BUY` + `CRAFT`
- trades with yourself (`from == to`) are ignored by every trade stat
- `top_partners`: up to 3 counterparties by number of trades (both directions), then name
- unknown player → exit 1 with `error: player 'X' not found`

### `alerts --format json`

An array of `{"detector", "player", "tick", "severity", "detail"}` with `severity` in
lowercase, in `run_all` order. Without `--detector`, use `config::default_detectors()`.
`--player` and `--min-severity` filter the output.

## Done when

- [ ] `cargo test` passes and `cargo clippy` is clean
- [ ] Errors read well: try a missing file, a bad detector spec, an unknown player
- [ ] `cargo install --path .` works and `shardwatch --help` is something you'd be proud of
- [ ] `main` is short: parsing, dispatch and error→exit-code mapping only

## 🔎 The case

```bash
shardwatch alerts ../../../data/shards/*.log --min-severity high
shardwatch player <your fan_out suspect> ../../../data/shards/*.log
shardwatch player <their top partner> ../../../data/shards/*.log
```

Do the books balance? For each suspect, compare `gold` against
`starting_gold + gold_earned + gold_received − gold_sent − gold_spent`. One player's
numbers are impossible. You now know **who**, and roughly **how much**. You don't know
**how**, and the GMs won't ban anyone on a spreadsheet. That's exercise 05.

## Stretch goals

- Add `--format csv` for `alerts` (no new crates, or try the `csv` crate).
- Add shell completions with `clap_complete` (`shardwatch completions zsh`).
- Colorize text output only when stdout is a terminal (`std::io::IsTerminal`).

## Rust concepts you'll meet

| Concept | Where to read |
|---|---|
| clap derive tutorial | [docs.rs/clap › _derive::_tutorial](https://docs.rs/clap/latest/clap/_derive/_tutorial/index.html) |
| serde | [serde.rs](https://serde.rs) |
| anyhow | [docs.rs/anyhow](https://docs.rs/anyhow) |
| Command-line apps in Rust | [rust-cli.github.io/book](https://rust-cli.github.io/book/) |
| Testing binaries | [docs.rs/assert_cmd](https://docs.rs/assert_cmd) |

<details>
<summary>💡 Hints (open only if stuck)</summary>

- `#[arg(value_parser = my_fn)]` with `fn my_fn(s: &str) -> Result<String, String>` lets
  clap reject bad detector specs with exit code 2 and a nice message.
- `#[arg(long, value_enum, default_value_t = Format::Text, global = true)]` makes
  `--format` work after any subcommand.
- `fn main() -> ExitCode` plus `fn run(cli: Cli) -> anyhow::Result<()>` keeps error
  handling in one place. `eprintln!("error: {e:#}")` prints the whole context chain.
- `#[serde(rename_all = "lowercase")]` on an enum, or a small `From<&Alert>` impl, gets
  you `"severity": "high"`.

</details>
