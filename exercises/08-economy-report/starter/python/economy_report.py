#!/usr/bin/env python3
"""Aethermoor economy report, written by the data science team.

It works, but it's slow: fine for one day of logs, useless for a season. Your job (see
the exercise README) is to give it a Rust engine without changing its output.

    python3 python/economy_report.py ../../../data/shards                 # pure Python
    python3 python/economy_report.py ../../../data/shards --engine rust   # your module

This file is also the *reference implementation*: the tests compare `shardwatch_native`
against `parse_line` and `analyze` below, so don't change their behaviour.
"""
from __future__ import annotations

import argparse
import os
import sys
import time
from dataclasses import dataclass, field

KINDS = {
    "LOGIN": ("player", "gold"),
    "LOGOUT": ("player",),
    "ZONE": ("player", "from", "to"),
    "KILL": ("player", "target", "gold"),
    "LOOT": ("player", "item", "qty"),
    "VENDOR_SELL": ("player", "item", "qty", "gold"),
    "VENDOR_BUY": ("player", "item", "qty", "gold"),
    "CRAFT": ("player", "item", "cost"),
    "TRADE": ("id", "from", "to", "gold"),
    "HANDOFF": ("player", "from_shard", "snapshot_tick", "gold"),
    "CHAT": ("player", "channel", "msg"),
}
NUMERIC = {"tick", "shard", "seq", "gold", "qty", "cost", "id", "from_shard", "snapshot_tick"}
LIMITS = {"shard": 255, "from_shard": 255, "qty": 2**32 - 1}


def _tokenize(line: str) -> list[str] | None:
    tokens, i, n = [], 0, len(line)
    while i < n:
        while i < n and line[i].isspace():
            i += 1
        if i >= n:
            break
        start = i
        while i < n and not line[i].isspace():
            if line[i] == '"':
                close = line.find('"', i + 1)
                if close == -1:
                    return None
                i = close + 1
                break
            i += 1
        tokens.append(line[start:i])
    return tokens


def _number(value: str, field_name: str) -> int | None:
    if not value.isascii() or not value.isdigit():
        return None
    n = int(value)
    if n > LIMITS.get(field_name, 2**64 - 1):
        return None
    return n


def parse_line(line: str) -> dict | None:
    """Parse one log line into a dict, or None if it's malformed.

    {"tick": 13, "shard": 4, "seq": 6, "kind": "TRADE", "id": 1, "from": "A", "to": "B", "gold": 50}

    Only the fields the kind requires are included (extra fields are ignored). Numeric
    fields are ints, everything else is str (quoted values without their quotes).
    """
    if not line.strip():
        return None
    tokens = _tokenize(line)
    if tokens is None or len(tokens) < 4:
        return None
    event: dict = {}
    for key, tok in zip(("tick", "shard", "seq"), tokens[:3]):
        if not tok.startswith(key + "="):
            return None
        n = _number(tok[len(key) + 1:], key)
        if n is None:
            return None
        event[key] = n
    kind = tokens[3]
    if kind not in KINDS:
        return None
    event["kind"] = kind
    fields = {}
    for tok in tokens[4:]:
        if "=" not in tok:
            return None
        k, v = tok.split("=", 1)
        if v.startswith('"') and v.endswith('"') and len(v) >= 2:
            v = v[1:-1]
        fields[k] = v
    for name in KINDS[kind]:
        if name not in fields:
            return None
        if name in NUMERIC:
            n = _number(fields[name], name)
            if n is None:
                return None
            event[name] = n
        else:
            event[name] = fields[name]
    return event


@dataclass(frozen=True)
class Mismatch:
    player: str
    tick: int
    shard: int
    from_shard: int
    snapshot_tick: int
    carried: int
    expected: int

    @property
    def duped(self) -> int:
        return self.carried - self.expected


@dataclass(frozen=True)
class EconomyReport:
    events: int
    malformed: int
    earned: dict[str, int] = field(default_factory=dict)
    supply: list[tuple[int, int]] = field(default_factory=list)
    mismatches: list[Mismatch] = field(default_factory=list)

    def duped_by_player(self) -> dict[str, int]:
        out: dict[str, int] = {}
        for m in self.mismatches:
            out[m.player] = out.get(m.player, 0) + m.duped
        return out


def _apply(gold: dict[str, int], e: dict) -> None:
    """Global ledger rules (same as the Rust Ledger). Invalid events are ignored."""
    k = e["kind"]
    if k in ("LOGIN", "HANDOFF"):
        gold[e["player"]] = e["gold"]
    elif k in ("KILL", "VENDOR_SELL"):
        if e["player"] in gold:
            gold[e["player"]] += e["gold"]
    elif k in ("VENDOR_BUY", "CRAFT"):
        p, amount = e["player"], e.get("gold", e.get("cost"))
        if p in gold and gold[p] >= amount:
            gold[p] -= amount
    elif k == "TRADE":
        a, b, amount = e["from"], e["to"], e["gold"]
        if a != b and a in gold and b in gold and gold[a] >= amount:
            gold[a] -= amount
            gold[b] += amount


def analyze(paths: list[str], bucket: int = 500) -> EconomyReport:
    """Replay all shard logs as one world.

    - events / malformed: line counts over all files
    - earned: gold from KILL + VENDOR_SELL per player
    - supply: [(bucket_start_tick, total_gold_after_bucket), ...] for every bucket that
      has at least one event, in tick order
    - mismatches: HANDOFFs whose carried gold differs from the player's global balance
      (players not seen before are not mismatches), in event order
    """
    if bucket <= 0:
        raise ValueError("bucket must be positive")
    events: list[dict] = []
    malformed = 0
    for path in paths:
        with open(path, encoding="utf-8") as f:
            for line in f.read().splitlines():
                e = parse_line(line)
                if e is None:
                    malformed += 1
                else:
                    events.append(e)
    events.sort(key=lambda e: (e["tick"], e["shard"], e["seq"]))

    earned: dict[str, int] = {}
    gold: dict[str, int] = {}
    supply: list[tuple[int, int]] = []
    mismatches: list[Mismatch] = []
    current = None
    for e in events:
        b = e["tick"] // bucket * bucket
        if b != current:
            if current is not None:
                supply.append((current, sum(gold.values())))
            current = b
        if e["kind"] in ("KILL", "VENDOR_SELL"):
            earned[e["player"]] = earned.get(e["player"], 0) + e["gold"]
        if e["kind"] == "HANDOFF" and e["player"] in gold and gold[e["player"]] != e["gold"]:
            mismatches.append(Mismatch(e["player"], e["tick"], e["shard"], e["from_shard"],
                                       e["snapshot_tick"], e["gold"], gold[e["player"]]))
        _apply(gold, e)
    if current is not None:
        supply.append((current, sum(gold.values())))
    return EconomyReport(len(events), malformed, earned, supply, mismatches)


def print_report(r, took: float, engine: str) -> None:
    print(f"Aethermoor economy report ({engine} engine, {took * 1000:.0f} ms)")
    print(f"  {r.events} events, {r.malformed} malformed lines")
    if r.supply:
        first, last = r.supply[0][1], r.supply[-1][1]
        print(f"  gold supply: {first} -> {last} ({(last - first) / max(first, 1):+.0%})")
    print("  top earners:")
    for name, g in sorted(r.earned.items(), key=lambda kv: (-kv[1], kv[0]))[:5]:
        print(f"    {name:<16} {g:>8}")
    duped = r.duped_by_player()
    print(f"  handoff mismatches: {len(r.mismatches)}")
    for name, g in sorted(duped.items(), key=lambda kv: -kv[1]):
        print(f"    {name:<16} {g:>+8} gold")


def main() -> None:
    ap = argparse.ArgumentParser(description="Aethermoor economy report")
    ap.add_argument("data_dir")
    ap.add_argument("--engine", choices=["python", "rust"], default="python")
    ap.add_argument("--bucket", type=int, default=500)
    args = ap.parse_args()
    paths = sorted(os.path.join(args.data_dir, f) for f in os.listdir(args.data_dir) if f.endswith(".log"))
    if args.engine == "rust":
        try:
            import shardwatch_native as engine
        except ImportError:
            sys.exit("shardwatch_native is not installed: run `maturin develop --release` first")
    else:
        engine = sys.modules[__name__]
    start = time.perf_counter()
    report = engine.analyze(paths, args.bucket)
    print_report(report, time.perf_counter() - start, args.engine)


if __name__ == "__main__":
    main()
