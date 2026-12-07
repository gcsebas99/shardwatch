# 06 · GM Console API

> *Your incident report went up the chain and came back with a request: the Game Masters
> want a console. A backend first: an HTTP API they can query for players, alerts and
> the handoff mismatches you found, plus a place to open and track investigation cases.
> It has to run in a container like every other service in the studio.*

**Estimated time:** 5–7 hours · **Crates allowed:** `axum`, `tokio`, `sqlx` (SQLite), `tower-http`, `tracing`, `tracing-subscriber` (+ `serde`, `anyhow`, `thiserror`)

## Learning goals

- **async/await** in Rust: futures are lazy, `#[tokio::main]`, the runtime, and
  `spawn_blocking` for CPU-heavy or blocking work
- **axum**: routers, extractors (`State`, `Path`, `Query`, `Json`), handlers as plain
  async functions, shared state with `Arc`
- Turning errors into HTTP responses with `IntoResponse` and one `ApiError` enum
- Validation: typed query structs, serde enums, and what axum rejects for you (400/422)
- **sqlx** with SQLite: connection pools, runtime-checked queries, `FromRow`,
  `RETURNING`, custom types (`sqlx::Type`)
- Structured logging with `tracing`, configuration from environment variables
- **Graceful shutdown** (SIGTERM from Docker)
- **Docker**: multi-stage builds for small images, volumes, `docker compose`

Coming from Flask: `Router::route` is `@app.route`, extractors are `request.args` /
`request.json` with types, `State` is your `app.config`/`g`, and `IntoResponse` is
`make_response`, checked at compile time.

## What's given

Everything under `src/` except `app.rs`, `db.rs` and `main.rs` is known-good code from
earlier exercises. `world::World::load(dir)` parses a data directory, replays it, and
gives you a `Ledger`, the default detectors' `alerts`, the `mismatches`, and a gold
`supply` series. The world never changes after startup.

## The API contract

All responses are JSON. Errors are `{"error": "<message>"}` with the status below.

| Method | Path | Success | Notes |
|---|---|---|---|
| GET | `/health` | 200 `{"status":"ok","players":N,"events":M}` | |
| GET | `/players` | 200 `[Player]` | query: `online` (bool), `zone`, `min_gold` (u64), `sort` = `gold` (default, desc, ties by name) \| `name` (asc), `limit` (default 50, must be 1–500 → else **400** mentioning `limit`). Unparseable values → 400 |
| GET | `/players/{name}` | 200 `Player` | unknown → **404** |
| GET | `/alerts` | 200 `[Alert]` | query: `min_severity` = `low`\|`medium`\|`high` (else 400), `player` |
| GET | `/mismatches` | 200 `[Mismatch]` | |
| GET | `/economy/supply` | 200 `[{"tick","total_gold"}]` | `world.supply` as-is |
| POST | `/cases` | **201** `Case` | body `{"player","note"}`. Unknown player → 404. Missing field → 422 |
| GET | `/cases` | 200 `[Case]` | ordered by id. Query: `status` |
| GET | `/cases/{id}` | 200 `Case` | unknown → 404, non-numeric id → 400 |
| PATCH | `/cases/{id}` | 200 `Case` | body `{"status"?, "note"?}`. Omitted fields stay unchanged. Bad status → 422 |

```text
Player   {"name", "gold", "zone" (string|null), "online", "event_count"}
Alert    {"detector", "player", "tick", "severity" ("low"|"medium"|"high"), "detail"}
Mismatch {"player", "tick", "shard", "from_shard", "snapshot_tick", "carried", "expected", "duped"}
Case     {"id", "player", "note", "status" ("open"|"investigating"|"closed"), "created_at" (unix seconds)}
```

Cases live in SQLite (one `cases` table, created at startup if missing). Everything else
is served from the in-memory `World`.

## Tasks

1. **`app.rs`**: `build_app`, state, handlers, `ApiError`. Run the tests often; they call
   the router in-process with `tower::ServiceExt::oneshot`, so no ports are involved.
2. **`db.rs`**: pool, schema, queries.
3. **`main.rs`**: env config, tracing, `TraceLayer`, graceful shutdown. Then try it:

   ```bash
   cargo run --release
   curl -s localhost:8080/health
   curl -s 'localhost:8080/players?limit=5' | jq
   curl -s -XPOST localhost:8080/cases -H 'content-type: application/json' \
        -d '{"player":"<your culprit>","note":"handoff dupe, see mismatches"}' | jq
   ```

4. **Docker**: write `solution/Dockerfile` and `solution/compose.yaml`:
   - multi-stage: build in a `rust` image, run in a slim one (`debian:bookworm-slim` or
     `gcr.io/distroless/cc-debian12`). Aim for a final image **under 120 MB**
   - cache dependencies between builds (copy `Cargo.toml`/`Cargo.lock` first, or use
     `cargo-chef`, or BuildKit cache mounts)
   - run as a non-root user
   - compose: mount `../../../data/shards` read-only at `/data`, keep the SQLite file
     on a named volume, map port 8080, set `SHARDWATCH_DATA_DIR` and `DATABASE_URL`
   - `docker compose up --build`, then the same `curl`s. `docker compose down` should
     stop it in about a second (graceful shutdown), not after Docker's 10-second kill timeout

## Done when

- [ ] `cargo test` passes and `cargo clippy` is clean
- [ ] No `.unwrap()` in handlers. Every failure path is an `ApiError`
- [ ] The server logs one line per request (method, path, status, latency)
- [ ] `docker compose up --build` works, the image is small, a case survives a container restart
- [ ] You can explain why `World` needs no `Mutex` but the DB needs a pool

## 🔎 The case

Open a case against the culprit through the API, with your incident report from 05 as
the note. Look at `/economy/supply`: can you see the dupes in it, or are they hidden by
the normal growth of the economy? (Keep the question in mind for exercise 07.)

## Stretch goals

- `GET /players/{name}/timeline?from=&to=`: that player's events. You'll need to keep
  the events in `World` (memory!) or re-read the logs (I/O!). Pick and justify.
- Add OpenAPI docs with `utoipa` and serve Swagger UI.
- Swap SQLite for Postgres in compose (sqlx makes this mostly a URL and feature change).
- Add `tower-http`'s `CorsLayer` and `CompressionLayer`, and measure the response size difference.

## Rust concepts you'll meet

| Concept | Where to read |
|---|---|
| async Rust | [Async Book](https://rust-lang.github.io/async-book/) · [Tokio tutorial](https://tokio.rs/tokio/tutorial) |
| axum | [docs.rs/axum](https://docs.rs/axum) · [axum examples](https://github.com/tokio-rs/axum/tree/main/examples) |
| Error handling in axum | [`axum::error_handling`](https://docs.rs/axum/latest/axum/error_handling/index.html) |
| sqlx | [docs.rs/sqlx](https://docs.rs/sqlx) |
| tracing | [docs.rs/tracing](https://docs.rs/tracing) |
| Graceful shutdown | [axum example](https://github.com/tokio-rs/axum/tree/main/examples/graceful-shutdown) |

<details>
<summary>💡 Hints (open only if stuck)</summary>

- **`sqlite::memory:` gotcha**: every connection in a pool gets its *own* empty
  in-memory database. Your table will "disappear" on the second connection. Use
  `max_connections(1)` for in-memory URLs (or a shared-cache URL).
- `SqliteConnectOptions::from_str(url)?.create_if_missing(true)` saves you from
  "unable to open database file".
- `UPDATE ... SET status = COALESCE(?, status), note = COALESCE(?, note) WHERE id = ? RETURNING *`
  handles optional PATCH fields in one query, and `fetch_optional` gives you the 404.
- A Rust enum stored as TEXT: `#[derive(sqlx::Type)] #[sqlx(rename_all = "lowercase", type_name = "TEXT")]`.
- Handlers can return `Result<impl IntoResponse, ApiError>`; `(StatusCode::CREATED, Json(case))` is a valid response.
- In Docker, `0.0.0.0` (not `127.0.0.1`) is the address to bind.

</details>
