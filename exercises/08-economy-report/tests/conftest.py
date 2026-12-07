"""Shared pytest setup for exercise 08.

The pure-Python reference (`economy_report.py`) is imported from `starter/python`, which
never changes, so your solution is always compared against the original behaviour.
"""
import os
import subprocess
import sys
from pathlib import Path

import pytest

HERE = Path(__file__).resolve().parent
EXERCISE = HERE.parent
REPO = EXERCISE.parent.parent
sys.path.insert(0, str(EXERCISE / "starter" / "python"))


@pytest.fixture(scope="session")
def fixture_paths() -> list[str]:
    return sorted(str(p) for p in (HERE / "fixtures").glob("*.log"))


@pytest.fixture(scope="session")
def real_paths() -> list[str]:
    paths = sorted(str(p) for p in (REPO / "data" / "shards").glob("*.log"))
    assert paths, "run tools/generate_logs.py if data/shards is missing"
    return paths


@pytest.fixture(scope="session")
def big_paths(tmp_path_factory) -> list[str]:
    """A ~5x dataset, generated once per test session."""
    out = tmp_path_factory.mktemp("big")
    subprocess.run(
        [sys.executable, str(REPO / "tools" / "generate_logs.py"), "--scale", "5", "--out", str(out)],
        check=True,
        capture_output=True,
    )
    return sorted(str(p) for p in out.glob("*.log"))
