#!/usr/bin/env python3
"""Check your solution to the Aethermoor gold-dupe case without spoiling it.

Usage:
    python3 tools/check_answer.py <culprit_name> <total_duped_gold> [--data data/shards]

The answer is stored only as a SHA-256 hash, so reading this file won't help you.
"""
import argparse
import hashlib
import os

ap = argparse.ArgumentParser()
ap.add_argument("culprit")
ap.add_argument("duped_gold", type=int)
ap.add_argument("--data", default=os.path.join(os.path.dirname(__file__), "..", "data", "shards"))
args = ap.parse_args()

with open(os.path.join(args.data, "ANSWER.sha256"), encoding="utf-8") as f:
    expected = f.read().strip()
guess = hashlib.sha256(f"{args.culprit.strip().lower()}:{args.duped_gold}".encode()).hexdigest()
if guess == expected:
    print("CASE CLOSED. The economy of Aethermoor thanks you.")
else:
    print("Not quite. Either the name or the gold total is off. Keep digging.")
    raise SystemExit(1)
