# 08 · The Economy Report

> *Final stretch. The data science team owns the official economy report, a Python
> script the whole studio trusts. It takes seconds per day of logs, and they want to run
> it over a whole season. They will not rewrite it in Rust, and they shouldn't have to.
> Give them a drop-in native engine: same function names, same results, an order of
> magnitude faster. Then run the season report that officially closes the case.*

**Estimated time:** 4–6 hours · **Crates allowed:** `pyo3`, `rayon` · **Python:** 3.10+, `maturin`, `pytest`

## Learning goals

- Writing a Python extension module in Rust with **PyO3**: `#[pymodule]`,
  `#[pyfunction]`, `#[pyclass]`, `#[pymethods]`, `#[getter]`, default arguments
- Conversions at the boundary: `PathBuf` from `str`/`pathlib.Path`, `HashMap` → `dict`,
  `Vec<(u64, u64)>` → `list[tuple]`, `Option<T>` → `None`, building a `PyDict` by hand
- Mapping Rust errors to Python exceptions (`FileNotFoundError`, `ValueError`)
- **The GIL**: releasing it with `py.detach(...)` so Python threads keep running,
  then using every core with rayon inside
- Immutable Python objects from Rust (`#[pyclass(frozen, get_all)]`) and `__repr__`
- Building and packaging with **maturin** (`maturin develop`, wheels, `abi3`)
- Where the speed actually comes from, and the cost of crossing the boundary

## Setup

```bash
cd exercises/08-economy-report/solution
python3 -m venv .venv && source .venv/bin/activate      # or: uv venv && source .venv/bin/activate
pip install maturin pytest                              # or: uv pip install maturin pytest

python python/economy_report.py ../../../data/shards    # the slow, trusted original
maturin develop --release                               # build + install shardwatch_native into the venv
pytest ../tests -v                                      # the spec
```

After every Rust change: `maturin develop --release`, then `pytest ../tests`.

## What's given

- `python/economy_report.py`: the data team's script. Its `parse_line` and `analyze`
  are the **reference implementation**: the tests compare your module against the
  pristine copy in `starter/python`. It already supports `--engine rust`.
- `src/events.rs`, `ledger.rs`, `ingest.rs`, `audit.rs`: known-good Rust from earlier
  exercises.
- `Cargo.toml` + `pyproject.toml`: a working maturin setup (have a look at both).

## Tasks

1. **`src/analysis.rs`**: `analyze` in pure Rust: parallel parse with rayon, merge,
   then one pass for `earned`, `supply` and `mismatches`. Match the Python docstring
   exactly (bucket semantics!). You can unit test this with plain `cargo test`.
2. **`src/lib.rs`**: the bindings. The doc comment at the top is the full Python API.
   - `parse_line` → `dict | None`, with exactly the reference's keys and types
   - `analyze(paths, bucket=500)` → `EconomyReport`, releasing the GIL while it works
   - `EconomyReport`, `Mismatch` as frozen classes, `duped` as a computed property,
     `duped_by_player()`, `__repr__`
   - errors: missing file → `FileNotFoundError`, `bucket <= 0` → `ValueError`
3. Run both engines and compare:

   ```bash
   python python/economy_report.py ../../../data/shards --engine python
   python python/economy_report.py ../../../data/shards --engine rust
   python3 ../../../tools/generate_logs.py --scale 20 --out ../../../data/big
   python python/economy_report.py ../../../data/big --engine python
   python python/economy_report.py ../../../data/big --engine rust
   ```

## Done when

- [ ] `pytest ../tests` passes, including the **≥ 5x speedup** and **GIL release** tests
- [ ] `cargo clippy` is clean
- [ ] No `unwrap()`/`expect()` in `lib.rs`. Every failure becomes a Python exception
- [ ] You can explain why calling `sw.parse_line` once per line from a Python loop is
      *not* much faster than pure Python, while `sw.analyze` is (the review will ask;
      measure it if unsure)

## 🔎 Closing the case

Run the season report on the big dataset with the Rust engine. The culprit at scale 20
is the same character, but the totals differ: `data/big/ANSWER.sha256` was written
alongside it, so check it with
`python3 ../../../tools/check_answer.py <name> <gold> --data ../../../data/big`.

Then write the final incident report in `solution/INCIDENT.md`: who, how much, how the
exploit works, how you proved it, and what the game team must fix in the handoff
protocol. You've earned it. 🗡️

## Stretch goals

- Ship type hints: a `shardwatch_native.pyi` stub file next to the module (maturin
  picks it up), so editors autocomplete `EconomyReport`.
- `maturin build --release` and install the wheel in a fresh venv. Why does `abi3` mean
  you build it once for every Python ≥ 3.10?
- Add `sw.analyze_iter(lines: Iterable[str])` that accepts any Python iterable, and
  measure the cost of pulling each line across the boundary.
- Expose a streaming API: a `#[pyclass]` that implements `__iter__`/`__next__` and
  yields events lazily.

## Rust concepts you'll meet

| Concept | Where to read |
|---|---|
| PyO3 user guide | [pyo3.rs](https://pyo3.rs) |
| Classes | [pyo3.rs › class](https://pyo3.rs/latest/class.html) |
| The GIL / `detach` | [pyo3.rs › parallelism](https://pyo3.rs/latest/parallelism.html) |
| Type conversions | [pyo3.rs › conversions](https://pyo3.rs/latest/conversions/tables.html) |
| Error handling | [pyo3.rs › exceptions](https://pyo3.rs/latest/exception.html) |
| maturin | [maturin.rs](https://www.maturin.rs) |

> PyO3 moves fast. This exercise targets **PyO3 0.30**, where the GIL-releasing call is
> `py.detach(...)` (older guides say `allow_threads`) and the module is declared as
> `#[pymodule] mod shardwatch_native { ... }`.

<details>
<summary>💡 Hints (open only if stuck)</summary>

- `#[pyfunction] #[pyo3(signature = (paths, bucket = 500))] fn analyze(py: Python<'_>, paths: Vec<PathBuf>, bucket: i64) -> PyResult<EconomyReport>`.
  Take `bucket` as a signed int so `-5` reaches your check instead of failing conversion
  with an `OverflowError`.
- `py.detach(|| crate::analysis::analyze(&paths, bucket as u64))`: inside the closure
  you may not touch Python objects. That's the point, and the compiler enforces it.
- `#[pyclass(frozen, get_all)]` on a struct with `String`, `u64`, `Vec<...>`, `HashMap<...>`
  fields gives you read-only attributes. A field holding other `#[pyclass]` values needs
  `#[derive(Clone)]` on that class.
- `PyFileNotFoundError::new_err(msg)` when `err.kind() == io::ErrorKind::NotFound`.
- `PyDict::new(py)` + `d.set_item("tick", e.tick)?` builds `parse_line`'s result.

</details>
