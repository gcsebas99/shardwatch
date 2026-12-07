//! Given: compare the sequential and concurrent versions.
//!
//! cargo run --release --bin bench -- ../../../data/shards
//! For a meaningful benchmark generate a bigger dataset first:
//!   python3 ../../../tools/generate_logs.py --scale 20 --out ../../../data/big
//!   cargo run --release --bin bench -- ../../../data/big

use std::path::PathBuf;
use std::time::{Duration, Instant};

use shardwatch::{ingest, pipeline, stats};

fn time<T>(label: &str, f: impl FnOnce() -> T) -> (T, Duration) {
    let start = Instant::now();
    let out = f();
    let took = start.elapsed();
    println!("{label:<34} {:>9.1} ms", took.as_secs_f64() * 1000.0);
    (out, took)
}

fn main() -> std::io::Result<()> {
    let dir = std::env::args().nth(1).unwrap_or_else(|| "../../../data/shards".into());
    let mut paths: Vec<PathBuf> = std::fs::read_dir(&dir)?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "log"))
        .collect();
    paths.sort();
    println!("{} files in {dir}, {} CPUs\n", paths.len(), std::thread::available_parallelism().map_or(1, |n| n.get()));

    let (seq, t_seq) = time("parse: sequential", || ingest::parse_files_sequential(&paths));
    let (par, t_par) = time("parse: one thread per file", || ingest::parse_files_parallel(&paths));
    let (seq, par) = (seq?, par?);
    assert_eq!(seq, par, "parallel parse must match sequential");
    println!("{:>45.1}x\n", t_seq.as_secs_f64() / t_par.as_secs_f64());

    let streams: Vec<_> = par.into_iter().map(|f| f.events).collect();
    let mut concatenated: Vec<_> = streams.concat();
    time("merge: concat + sort", || concatenated.sort_by_key(|e| (e.tick, e.shard, e.seq)));
    let (merged, _) = time("merge: k-way heap", || ingest::merge_streams(streams));
    assert_eq!(merged, concatenated);
    println!();

    for workers in [1, 2, 4, 8] {
        time(&format!("pipeline: {workers} workers"), || pipeline::run_pipeline(&paths, workers, 512)).0?;
    }
    println!();

    let (a, _) = time("gold earned: sequential", || stats::gold_earned_sequential(&merged));
    let (b, _) = time("gold earned: rayon", || stats::gold_earned_parallel(&merged));
    assert_eq!(a, b);
    Ok(())
}
