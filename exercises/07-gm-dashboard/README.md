# 07 · GM Dashboard

> *The API is live and the Game Masters love it, through `curl` and `jq`. They'd like a
> window. One native app: the economy on a chart, the player list on the side, click a
> name and see everything about them. It must never freeze, even when the API is slow
> or down.*

**Estimated time:** 4–6 hours · **Crates allowed:** `eframe`/`egui`, `egui_plot`, `reqwest` (blocking), `serde`, `anyhow`

## Learning goals

- **Immediate-mode GUI** with egui: the UI is a function of your state, redrawn every
  frame. No widgets to keep in sync, no callbacks
- Separating **logic from drawing** so the logic is unit-testable (`state.rs` has no egui in it)
- Keeping a UI responsive: background threads + `mpsc` channels + `try_recv` + waking
  the UI from another thread (`request_repaint`)
- Closures that cross threads: `impl Fn() + Send + 'static`, and why each bound is there
- A blocking HTTP client (`reqwest::blocking`) with timeouts and error context
- Plotting with `egui_plot`
- Building a native desktop binary for your OS (`cargo build --release` → one executable)

> egui's API changes between versions. This exercise targets **egui/eframe 0.38**, where
> `eframe::App` has `logic()` (non-drawing work) and `ui()` (drawing), and panels are
> `egui::Panel::top/left(...)` + `CentralPanel`, all `.show(ui, ...)`. Older tutorials
> use `update(ctx)` and `TopBottomPanel`/`SidePanel`. If you look something up, check
> [docs.rs/egui/0.38](https://docs.rs/egui/0.38) and the [egui demo](https://www.egui.rs).

## Tasks

`model.rs` (the API's JSON shapes) and `main.rs` (arguments, window) are given.

1. **`state.rs`**: implement every `todo!()`. Pure logic, fully tested.
2. **`source.rs`**: `load_snapshot_file`, `fetch_snapshot` (4 GETs to the exercise 06
   API), and `spawn_loader` (background thread → channel).
3. **`app.rs`**: build the UI described in the module doc:
   - top bar: title, source, **Refresh** button, status (spinner while loading, red
     error text on failure, without losing the data already on screen), headline stats
   - left: search, *online only*, min-gold slider, sort toggle, scrollable clickable list
   - center: gold supply line chart with **markers on the biggest jumps** and
     **vertical lines at every mismatch tick**; below it, the selected player's
     details, alerts and mismatches
4. Run it both ways:

   ```bash
   # offline, from the shipped snapshot (contains spoilers for exercise 05!)
   cargo run --release -- --file assets/snapshot.json

   # live, against your exercise 06 server (cargo run there first, or docker compose up)
   cargo run --release -- --url http://localhost:8080
   ```

   Stop the API while the dashboard is open and press Refresh. The UI must stay usable
   and show the error.

## Done when

- [ ] `cargo test` passes and `cargo clippy` is clean
- [ ] `app.rs` contains no filtering/sorting/math. It only calls `state` methods
- [ ] The UI never blocks: no `recv()`, no HTTP, no file I/O in `logic`/`ui`
- [ ] Both `--file` and `--url` modes work; a dead API shows an error, not a frozen window

## 🔎 The case

Look at the supply chart. The biggest jumps are **not** the dupes. They're the early
game, when players log in for the first time with their starting gold. Now look at your
mismatch lines. Each dupe is small next to normal economic growth, which is exactly why
nobody noticed for weeks. Take a screenshot of the culprit's panel for the case file.

## Stretch goals

- Auto-refresh every N seconds (a timer checked in `logic`, plus `request_repaint_after`).
- Remember filters and window size between runs (`eframe` persistence feature + `serde`).
- Show alert severities as colored badges and make the list sortable by alert count.
- **Run it in a browser**: eframe also compiles to WebAssembly. With
  [trunk](https://trunkrs.dev), most of the app works unchanged. The parts that don't
  (threads, blocking HTTP, files) are a lesson in themselves.

## Rust concepts you'll meet

| Concept | Where to read |
|---|---|
| egui | [docs.rs/egui](https://docs.rs/egui/0.38) · [egui.rs demo + source](https://www.egui.rs) |
| eframe | [docs.rs/eframe](https://docs.rs/eframe/0.38) · [eframe template](https://github.com/emilk/eframe_template) |
| egui_plot | [docs.rs/egui_plot](https://docs.rs/egui_plot) |
| Channels | [`std::sync::mpsc`](https://doc.rust-lang.org/std/sync/mpsc/) |
| reqwest blocking | [`reqwest::blocking`](https://docs.rs/reqwest/latest/reqwest/blocking/) |

<details>
<summary>💡 Hints (open only if stuck)</summary>

- `egui::Context` is cheap to clone and `Send`: `let ctx = ui.ctx().clone();` then
  `spawn_loader(source, move || ctx.request_repaint())`.
- In `logic`: `while let Ok(msg) = rx.try_recv() { self.state.handle(msg); }`
- Clicking a row while iterating `self.state.visible_players()` borrows `self.state`
  immutably, so you can't call `self.state.select()` inside the loop. Remember the
  clicked name in a local `Option<String>` and select after the loop.
- `egui_plot`: `Plot::new("supply").show(ui, |p| { p.line(Line::new("gold", PlotPoints::from(points))); p.vline(VLine::new("dupe", tick)); })`
- `reqwest::blocking::Client::builder().timeout(...)`, then `.error_for_status()`
  turns 404/500 into errors.

</details>
