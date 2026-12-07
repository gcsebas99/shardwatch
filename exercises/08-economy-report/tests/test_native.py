"""Acceptance tests for exercise 08. Do not edit: these are the spec.

Run from your solution folder, inside a virtualenv:
    maturin develop --release && pytest ../tests -v
"""
import pathlib
import threading
import time

import pytest

import economy_report as ref  # pure-Python reference implementation (starter/python)
import shardwatch_native as sw

LINES = [
    "tick=1 shard=0 seq=1 LOGIN player=A gold=5",
    "tick=1 shard=0 seq=2 LOGOUT player=A",
    "tick=2 shard=3 seq=9 ZONE player=A from=frostgate to=emberfall",
    "tick=3 shard=0 seq=1 KILL player=A target=drake gold=44 crit=yes",
    "tick=4 shard=0 seq=1 LOOT player=A item=moonpetal qty=3",
    "tick=5 shard=0 seq=1 VENDOR_SELL player=A item=bread qty=2 gold=8",
    "tick=6 shard=0 seq=1 VENDOR_BUY player=A item=torch qty=1 gold=9",
    "tick=7 shard=0 seq=1 CRAFT player=A item=oak_bow cost=70",
    "tick=8 shard=0 seq=1 TRADE gold=7 to=B id=3 from=A",
    "tick=9 shard=1 seq=1 HANDOFF player=A from_shard=11 snapshot_tick=90 gold=1234",
    'tick=10 shard=0 seq=1 CHAT player=A channel=world msg="lfg  dunmere keep"',
    '  tick=11 shard=0 seq=1 CHAT player=A channel=world msg=""  ',
]
BAD = [
    "",
    "   ",
    "!!! shard 4 watchdog !!!",
    "tick=5 shard=1 seq=1",
    "tick=5 shard=300 seq=1 LOGOUT player=A",
    "tick=1 shard=0 seq=1 TRAED from=A to=B gold=1",
    "tick=1 shard=0 seq=1 LOGIN gold=100",
    "tick=1 shard=0 seq=1 KILL player=A target=wolf gold=lots",
    "tick=1 shard=0 seq=1 VENDOR_SELL player=A item=bread qty=-2 gold=4",
    "tick=1 shard=0 seq=1 LOGOUT player=A oops",
    'tick=1 shard=0 seq=1 CHAT player=A channel=world msg="unterminated',
]


def as_tuples(mismatches):
    return [(m.player, m.tick, m.shard, m.from_shard, m.snapshot_tick, m.carried, m.expected, m.duped) for m in mismatches]


def assert_same_report(native, python):
    assert native.events == python.events
    assert native.malformed == python.malformed
    assert native.earned == python.earned
    assert list(native.supply) == list(python.supply)
    assert as_tuples(native.mismatches) == as_tuples(python.mismatches)
    assert native.duped_by_player() == python.duped_by_player()


# ------------------------------------------------------------------ parse_line

@pytest.mark.parametrize("line", LINES)
def test_parse_line_matches_reference(line):
    assert sw.parse_line(line) == ref.parse_line(line)


@pytest.mark.parametrize("line", BAD)
def test_parse_line_rejects_bad_lines(line):
    assert ref.parse_line(line) is None  # sanity check of the reference
    assert sw.parse_line(line) is None


def test_parse_line_types():
    d = sw.parse_line("tick=8 shard=0 seq=1 TRADE id=3 from=A to=B gold=7")
    assert d == {"tick": 8, "shard": 0, "seq": 1, "kind": "TRADE", "id": 3, "from": "A", "to": "B", "gold": 7}
    assert all(type(d[k]) is int for k in ("tick", "shard", "seq", "id", "gold"))
    assert type(d) is dict


def test_parse_line_matches_reference_on_real_data(real_paths):
    with open(real_paths[4], encoding="utf-8") as f:
        for line in f.read().splitlines():
            assert sw.parse_line(line) == ref.parse_line(line), line


# ------------------------------------------------------------------ analyze

def test_analyze_fixture(fixture_paths):
    r = sw.analyze(fixture_paths)
    assert r.events == 15
    assert r.malformed == 0
    assert as_tuples(r.mismatches) == [("Ash", 8, 2, 1, 3, 1000, 600, 400)]
    assert r.duped_by_player() == {"Ash": 400}
    assert_same_report(r, ref.analyze(fixture_paths))


def test_analyze_matches_reference_on_real_data(real_paths):
    assert_same_report(sw.analyze(real_paths), ref.analyze(real_paths))


@pytest.mark.parametrize("bucket", [1, 7, 500, 1000, 10**9])
def test_buckets(real_paths, bucket):
    assert list(sw.analyze(real_paths, bucket).supply) == list(ref.analyze(real_paths, bucket).supply)


def test_bucket_is_a_keyword_argument(fixture_paths):
    assert sw.analyze(fixture_paths, bucket=5).supply == sw.analyze(fixture_paths, 5).supply


def test_accepts_pathlib_paths(fixture_paths):
    r = sw.analyze([pathlib.Path(p) for p in fixture_paths])
    assert r.events == 15


def test_empty_input():
    r = sw.analyze([])
    assert (r.events, r.malformed, r.earned, list(r.supply), list(r.mismatches)) == (0, 0, {}, [], [])


# ------------------------------------------------------------------ errors & types

def test_missing_file_raises_file_not_found(fixture_paths):
    with pytest.raises(FileNotFoundError):
        sw.analyze(fixture_paths + ["/definitely/not/here.log"])


@pytest.mark.parametrize("bucket", [0, -5])
def test_bad_bucket_raises_value_error(fixture_paths, bucket):
    with pytest.raises(ValueError):
        sw.analyze(fixture_paths, bucket)


def test_results_are_immutable(fixture_paths):
    r = sw.analyze(fixture_paths)
    with pytest.raises(AttributeError):
        r.events = 0
    with pytest.raises(AttributeError):
        r.mismatches[0].carried = 0


def test_reprs(fixture_paths):
    r = sw.analyze(fixture_paths)
    assert repr(r) == "EconomyReport(events=15, malformed=0, mismatches=1)"
    assert "Ash" in repr(r.mismatches[0])
    assert type(r).__name__ == "EconomyReport"
    assert type(r.mismatches[0]).__name__ == "Mismatch"


# ------------------------------------------------------------------ performance

def test_at_least_5x_faster_than_python(big_paths):
    sw.analyze(big_paths[:1])  # warm-up
    t0 = time.perf_counter()
    native = sw.analyze(big_paths)
    t_native = time.perf_counter() - t0
    t0 = time.perf_counter()
    python = ref.analyze(big_paths)
    t_python = time.perf_counter() - t0
    assert_same_report(native, python)
    speedup = t_python / t_native
    print(f"\npython {t_python * 1000:.0f} ms, rust {t_native * 1000:.0f} ms, speedup {speedup:.1f}x")
    assert speedup >= 5, f"only {speedup:.1f}x faster. Built with --release?"


def test_releases_the_gil(big_paths):
    """While analyze() runs in one thread, another Python thread must keep running.

    If the GIL is held for the whole call, the main thread below freezes for the
    entire duration and we see one huge gap between its loop iterations.
    """
    result = {}
    go = threading.Event()

    def work():
        go.wait()
        result["r"] = sw.analyze(big_paths)

    worker = threading.Thread(target=work)
    worker.start()
    t_start = last = time.perf_counter()
    max_gap = 0.0
    go.set()
    while worker.is_alive():
        now = time.perf_counter()
        max_gap = max(max_gap, now - last)
        last = now
    duration = time.perf_counter() - t_start
    assert "r" in result
    print(f"\nanalyze took {duration * 1000:.0f} ms, longest main-thread stall {max_gap * 1000:.0f} ms")
    assert max_gap < max(0.05, duration * 0.5), "the main thread was blocked: release the GIL with py.detach"
