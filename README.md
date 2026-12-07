# ⚔️ Shardwatch

**Learn Rust by catching a cheater.** Eight hands-on exercises for developers who
already know another language, from your first `cargo new` to multithreaded pipelines,
an async web API in Docker, a native desktop app, and a Rust engine for a Python script.
All of it in one investigation.

---

> **Aethermoor** is a fantasy MMO running on twelve server shards. Lately the in-game
> economy is inflating. Prices climb, and gold appears that nobody farmed. Somebody has
> found a way to **duplicate gold**.
>
> You've just joined the Trust & Safety team. Your only evidence is the raw server event
> logs: logins, kills, trades, loot, chat, and players hopping between shards. Over eight
> exercises you'll build the tools to find the culprit, prove *how* they did it, and put
> those tools in the hands of the Game Masters.

---

## The exercises

| # | Exercise | You build | Rust topics | Crates |
|---|---|---|---|---|
| 01 | [First Contact](exercises/01-first-contact) | A log parser that survives garbage | toolchain, structs, enums, `match`, `Result`, custom errors, tests | std |
| 02 | [The Ledger](exercises/02-the-ledger) | An in-memory world ledger + zero-copy views | **ownership, borrowing, lifetimes**, `HashMap`, returning iterators | std |
| 03 | [Detectors](exercises/03-detectors) | Pluggable fraud detectors | **traits**, trait objects vs generics, closures, iterators | `thiserror` |
| 04 | [Case File](exercises/04-case-file) | A polished CLI (single binary) | `clap`, `serde`, `anyhow`, exit codes, stdin, testing binaries | `clap` `serde` `anyhow` |
| 05 | [Twelve Shards](exercises/05-twelve-shards) | Parallel ingest + the global audit that cracks the case | **threads, channels, `Arc`/`Mutex`/atomics, `Send`/`Sync`**, rayon, benchmarking | `rayon` |
| 06 | [GM Console API](exercises/06-gm-console-api) | An HTTP API with a database, in Docker | **async/await**, axum, sqlx, tracing, graceful shutdown, Docker | `axum` `tokio` `sqlx` |
| 07 | [GM Dashboard](exercises/07-gm-dashboard) | A native desktop dashboard | **egui** immediate-mode GUI, background loading, `egui_plot` | `eframe` `reqwest` |
| 08 | [The Economy Report](exercises/08-economy-report) | A Rust engine for a Python script | **PyO3**, the GIL, maturin, FFI boundaries | `pyo3` `rayon` |

Each exercise has a README with the story, learning goals, the exact spec, a "done when"
checklist, a 🔎 case clue, stretch goals, reading links, and collapsible hints. Plan for
roughly **30–45 hours** in total.

## Prerequisites

- **Rust** via [rustup](https://rustup.rs) (stable; the exercises use edition 2024)
- An editor with **rust-analyzer** (VS Code, Cursor, RustRover, Zed, Neovim...)
- **Python 3.10+** (the data generator, and exercise 08)
- **Docker** (exercise 06 only)
- Optional: [Claude Code](https://claude.com/claude-code) for the review loop below

## Quick start

```bash
git clone <this repo> shardwatch && cd shardwatch
cd exercises/01-first-contact/solution
cargo test        # lots of failures: that's your to-do list
```

The game logs are already in `data/shards/` (generated deterministically by
`tools/generate_logs.py`, so you can regenerate them any time).

## How each exercise is laid out

```
exercises/NN-name/
├── README.md     story, goals, spec, checklist, hints
├── starter/      pristine starting code. Never edit it
├── solution/     YOUR workspace (starts as a copy of starter/)
├── tests/        acceptance tests + fixtures, shared by solution/ and reference/
├── reference/    (review branches only) Claude-generated reference solution
└── REVIEW.md     (review branches only) solution vs reference report
```

The acceptance tests live outside the crate (`tests/`), and both `solution/` and
`reference/` point at them, so both are graded against exactly the same spec.

From exercise 02 on, each `starter/` includes **known-good versions** of the code from
earlier exercises. Every exercise stands on its own: a rough exercise 03 never makes
exercise 05 harder. The flip side: opening a later starter spoils earlier exercises, so
go in order.

## Branch workflow

| Branch | Contains |
|---|---|
| `main` | The unsolved project. Only starters, tests, docs. **Never commit solutions here** |
| `solve/NN-name` | Your solution to exercise NN, plus its `reference/` and `REVIEW.md`. **Never merged** |

```bash
git switch main
git switch -c solve/01-first-contact      # always branch from main
cd exercises/01-first-contact/solution
# ... work, commit as often as you like ...
```

Branch every exercise **from `main`**, not from your previous solve branch. Each
starter already contains what it needs. Push your `solve/*` branches if you want them on
GitHub. Anyone who clones the repo still gets a clean, unsolved `main`.

## The review loop (with Claude Code)

When your solution passes its tests, open Claude Code at the repo root on your solve branch:

```
/review-exercise 01
```

Claude will:

1. run the tests and clippy on **your** solution
2. write its own solution in `reference/`, **without looking at yours first**, from
   `starter/` and the same README, until it passes the same tests
3. compare the two and write `REVIEW.md`: what's good, what to improve (with code side
   by side), concepts to revisit, and a couple of follow-up challenges
4. commit `reference/` and `REVIEW.md` to your solve branch

Other commands:

- `/hint 03`: a nudge for exercise 03 based on where your code is now, without the answer
- `/check-exercise 03`: run the tests + clippy for your solution and explain any failures

The rules Claude follows live in [`CLAUDE.md`](CLAUDE.md).

## The case

Each README ends with a 🔎 clue. By exercise 05 you'll know **who** and **how much**.
Check your answer without spoilers (the answer is stored only as a hash):

```bash
python3 tools/check_answer.py <culprit> <total duped gold>
```

## Repo map

```
data/shards/          the 12 shard logs + ANSWER.sha256
docs/LOG_FORMAT.md    the log format spec (read it before exercise 01)
tools/                generate_logs.py, check_answer.py
exercises/            the 8 exercises
.claude/commands/     review-exercise, hint, check-exercise
CLAUDE.md             instructions for Claude Code in this repo
```

Pinned versions (APIs change between releases, so the READMEs note the important
differences): axum 0.8, sqlx 0.9, egui/eframe 0.38, egui_plot 0.39, PyO3 0.30.
