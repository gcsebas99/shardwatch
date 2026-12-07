//! `shardwatch_native`: a Rust engine for the economy report, importable from Python.
//!
//! The Python API you must provide (the tests check it exactly):
//!
//! ```python
//! import shardwatch_native as sw
//!
//! sw.parse_line("tick=1 shard=0 seq=1 LOGOUT player=A")
//! # -> {"tick": 1, "shard": 0, "seq": 1, "kind": "LOGOUT", "player": "A"}, or None
//!
//! r = sw.analyze(["a.log", pathlib.Path("b.log")], bucket=500)   # bucket defaults to 500
//! r.events, r.malformed          # int
//! r.earned                       # dict[str, int]
//! r.supply                       # list[tuple[int, int]]
//! r.mismatches                   # list[sw.Mismatch]
//! r.duped_by_player()            # dict[str, int]
//! repr(r)                        # "EconomyReport(events=…, malformed=…, mismatches=…)"
//!
//! m = r.mismatches[0]
//! m.player, m.tick, m.shard, m.from_shard, m.snapshot_tick, m.carried, m.expected, m.duped
//! ```
//!
//! - `EconomyReport` and `Mismatch` are immutable (assigning an attribute raises AttributeError)
//! - a missing file raises `FileNotFoundError`; `bucket <= 0` raises `ValueError`
//! - `analyze` must **release the GIL** while it works, so other Python threads keep running
//!
//! Modules `events`, `ledger`, `ingest`, `audit` are known-good. Your work: `analysis.rs`
//! and the bindings below.

pub mod analysis;
pub mod audit;
pub mod events;
pub mod ingest;
pub mod ledger;

#[pyo3::pymodule]
mod shardwatch_native {
    // TODO: #[pyfunction] parse_line, #[pyfunction] analyze,
    //       #[pyclass] EconomyReport and Mismatch (+ #[pymethods])
}
