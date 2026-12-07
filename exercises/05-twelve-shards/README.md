# 05 · Twelve Shards

> *Every shard's books balance on their own. That's the trick. Whatever is happening
> only shows up when you replay all twelve shards as **one world**, in true tick order,
> and watch players move between them. Twelve files, millions of lines on the live
> servers, and the GMs want answers before the next maintenance window. Time to use
> every core you've got.*

**Estimated time:** 4–6 hours · **Crates allowed:** `rayon`

## Learning goals

- **Scoped threads** (`std::thread::scope`): borrow data from the parent stack, no `'static`
- **Channels**: `mpsc::sync_channel` (bounded, back-pressure), dropping senders to signal "done"
- Shared state: `Arc`, `Mutex`, `AtomicUsize`, and keeping critical sections short
- `Send` and `Sync`: why `Rc` / `RefCell` don't cross threads, and how the compiler
  prevents data races at compile time ("fearless concurrency")
- Propagating errors out of threads (`JoinHandle<io::Result<T>>`) instead of panicking
- **Data parallelism** with `rayon` (`par_iter`, `fold`, `reduce`)
- `BinaryHeap` + `Reverse` + custom `Ord` for a k-way merge
- **Measuring** instead of guessing (`--release`, the `bench` binary)

## Tasks

`events.rs` and `ledger.rs` are known-good.

1. **`ingest::parse_files_parallel`**: one scoped thread per file, results in input order.
2. **`ingest::merge_streams`**: k-way merge with a `BinaryHeap`. Events can't be
   compared directly (`Event` isn't `Ord`), so you'll need a small wrapper type.
3. **`pipeline::run_pipeline`**: the producer/consumer design described in the doc
   comment. This is the meatiest task: readers, a bounded channel, a worker pool sharing
   one `Receiver`, atomics + mutex for results, clean error propagation.
4. **`stats::gold_earned_parallel`**: rayon `fold`/`reduce`.
5. **`audit::find_handoff_mismatches`**: the global replay. Short, once everything
   else is in place.
6. **`main.rs`**: crack the case (see the TODO) and verify:

   ```bash
   cargo run --release -- ../../../data/shards
   python3 ../../../tools/check_answer.py <player> <total duped gold>
   ```

## The compiler as a concurrency teacher (do this, it's part of the exercise)

Before you finish `run_pipeline`, break it on purpose and **read each error**:

1. Replace an `Arc` with `std::rc::Rc`.
2. Share the counter map without a `Mutex` (`Arc<BTreeMap<..>>`) and try to `insert`.
3. Use `std::thread::spawn` instead of `s.spawn` inside the scope and borrow `paths`.

Write down in your own words (a comment in `pipeline.rs` is fine) what each error was
protecting you from. In C++ or Go, each of these compiles and fails at runtime, maybe.

## Benchmark

```bash
python3 ../../../tools/generate_logs.py --scale 20 --out ../../../data/big   # ~50 MB, gitignored
cargo run --release --bin bench -- ../../../data/big
```

Look at the numbers critically. Is one thread per file always the best split? Why
doesn't the pipeline scale linearly with workers? **Is your k-way heap merge actually
faster than "concatenate and sort"?** (Hint: look up how Rust's `sort` handles input
that's already made of sorted runs.) Asymptotic complexity isn't the whole story, so
measure.

## Done when

- [ ] `cargo test` passes and `cargo clippy` is clean
- [ ] `python3 tools/check_answer.py` says **CASE CLOSED**
- [ ] No `unwrap()` on a `JoinHandle::join()` result that could hide an `io::Error`, and no
      thread can hang forever if a file is missing
- [ ] You can explain why `run_pipeline` doesn't deadlock (who drops which `Sender`, when)

## 🔎 The case

Each `Mismatch` is one exploited handoff. Look at `snapshot_tick`, the HANDOFF `tick`,
and what the culprit did on the **source** shard in between (`grep` is your friend).
Write a three-sentence incident report: who, how much, and *how the exploit works*. The
GMs will want it for exercise 06.

## Stretch goals

- Replace `Arc<Mutex<Receiver>>` with `crossbeam-channel`'s MPMC channel and compare.
- Make `run_pipeline` return per-file stats too (`Vec<(PathBuf, PipelineReport)>`).
- Parse with rayon instead of threads: `paths.par_iter().map(parse_file).collect()`.
  Two lines. Benchmark it against your scoped threads.
- Profile with `cargo flamegraph` (or Instruments on macOS) and find where the time goes.

## Rust concepts you'll meet

| Concept | Where to read |
|---|---|
| Threads, channels, shared state | [The Book ch. 16](https://doc.rust-lang.org/book/ch16-00-concurrency.html) |
| `Send` / `Sync` | [The Book ch. 16.4](https://doc.rust-lang.org/book/ch16-04-extensible-concurrency-sync-and-send.html) |
| Scoped threads | [`std::thread::scope`](https://doc.rust-lang.org/std/thread/fn.scope.html) |
| Atomics & memory ordering | [Rust Atomics and Locks, ch. 1–3 (free online)](https://marabos.nl/atomics/) |
| rayon | [docs.rs/rayon](https://docs.rs/rayon) |
| Worker pool pattern | [The Book ch. 21.2](https://doc.rust-lang.org/book/ch21-02-multithreaded.html) |

<details>
<summary>💡 Hints (open only if stuck)</summary>

- In a worker: `let Ok(batch) = rx.lock().unwrap().recv() else { break };` The lock is
  released at the end of that statement, *before* the batch is processed. Holding it
  while parsing would serialize your workers.
- Workers exit when `recv()` returns `Err`, which happens when **every** `Sender` is
  dropped. Clone one per reader and `drop` the original.
- `std::thread::scope` returns whatever its closure returns, so you can join reader
  handles inside it and return an `io::Result`.
- For the heap: `BinaryHeap` is a max-heap. Push `Reverse(item)` where `item` orders by
  `((tick, shard, seq), stream_index)`, and implement `Ord` by hand on the key only.
- rayon: `events.par_iter().fold(HashMap::new, |mut m, e| { ...; m }).reduce(HashMap::new, merge)`.

</details>
