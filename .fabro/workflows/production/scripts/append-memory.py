#!/usr/bin/env python3
"""Append a structured checkpoint to the durable project memory (vetka-memory.json).

Usage: append-memory.py <milestone> <checkpoint> [key=value ...]

The memory file lives under the Git directory (outside the worktree, so Fabro
command nodes never stage it into a milestone commit). It records, per
checkpoint: milestone, checkpoint name, timestamp (monotonic-epoch), the
resolved dependency SHA when known, the active milestone, the last commit on
the tree, and any caller-supplied key=value pairs. A `history` list is
appended on every call; `last` always holds the most recent entry.

This is the cheap, machine-writable half of the project memory. The human
half (docs/development/{progress,roadmap,handoff}.md) is still written by the
Docs node; this file only duplicates the structured facts so the next run's
Discovery stage can read them without re-deriving from git history.
"""
import json
import os
import subprocess
import sys
import time
from pathlib import Path

REPO = Path(subprocess.check_output(["git", "rev-parse", "--show-toplevel"], text=True).strip())
GIT_DIR = Path(subprocess.check_output(["git", "rev-parse", "--absolute-git-dir"], text=True).strip())
MEMORY = GIT_DIR / "vetka-memory.json"


def git(*args):
    return subprocess.check_output(["git", *args], text=True, cwd=REPO).strip()


def main():
    if len(sys.argv) < 3:
        sys.exit("append-memory: milestone and checkpoint required")
    milestone = sys.argv[1]
    checkpoint = sys.argv[2]
    extras = {}
    for pair in sys.argv[3:]:
        if "=" in pair:
            key, value = pair.split("=", 1)
            extras[key] = value

    head = git("rev-parse", "HEAD")
    active = None
    try:
        active = subprocess.check_output(
            ["bash", ".fabro/workflows/production/scripts/capture-baseline.sh", "--active"],
            text=True, cwd=REPO,
        ).strip()
    except subprocess.CalledProcessError:
        active = "unknown"

    memory = {}
    if MEMORY.is_file():
        try:
            memory = json.loads(MEMORY.read_text(encoding="utf-8"))
        except (json.JSONDecodeError, OSError):
            memory = {}

    entry = {
        "milestone": milestone,
        "checkpoint": checkpoint,
        "epoch": time.monotonic(),
        "head": head,
        "active_milestone": active,
        **extras,
    }
    memory.setdefault("history", []).append(entry)
    memory["last"] = entry
    memory.setdefault("milestones", {}).setdefault(milestone, {})[checkpoint] = entry
    MEMORY.parent.mkdir(mode=0o700, parents=True, exist_ok=True)
    MEMORY.write_text(json.dumps(memory, indent=2, ensure_ascii=False))
    print(f"[memory] {milestone}/{checkpoint} head={head[:12]} active={active}")


if __name__ == "__main__":
    main()
