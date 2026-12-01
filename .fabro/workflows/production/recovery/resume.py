#!/usr/bin/env python3
"""Durable resume handoff for an interrupted Fabro milestone stage.

Complements route.py. route.py classifies a SINGLE failed stage snapshot and
returns a routing status; when the per-stage retry budget is exhausted it
hard-stops the graph. This module records WHY the run stopped and the last
successful checkpoint into .git/vetka-recovery/<run>/resume.json so a later
`fabro resume` (or the autonomous planner) can re-enter at the right node
instead of re-deriving from scratch.

Modes:
  --record <stage> <attempt>   read the current run's failure (route.py's
                               classify logic), snapshot HEAD/status/diff and
                               write resume.json with {run, stage, attempt,
                               class, last_completed_stage, stop}.
  --last-active <milestone>    print the last checkpoint recorded for the
                               milestone from vetka-memory.json (or "unknown").
  --write-memory <milestone> <checkpoint>  append a structured checkpoint to
                               .git/vetka-memory.json (shared with the
                               autonomous workflow).

Never prints secrets or provider responses.
"""
import json
import os
import re
import subprocess
import sys
import time
from pathlib import Path

REPO = Path(subprocess.check_output(["git", "rev-parse", "--show-toplevel"], text=True).strip())
GIT_DIR = Path(subprocess.check_output(["git", "rev-parse", "--absolute-git-dir"], text=True).strip())
RECOVERY_DIR = GIT_DIR / "vetka-recovery"
MEMORY = GIT_DIR / "vetka-memory.json"
sys.dont_write_bytecode = True

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route

EVENT = re.compile(r"^\S+ +(INFO|ERROR|WARN) run\{id=([A-Z0-9]{26})\}: fabro_workflow::event::events: (.*)")
NODE = re.compile(r"Stage (started|completed|failed) node_id=\"([^\"]+)\"")


def last_completed_stage(log, stage_prefix):
    last = "discovery"
    for line in log.read_text(errors="replace").splitlines():
        event = EVENT.match(line)
        if not event:
            continue
        body = event.group(3)
        m = NODE.match(body)
        if not m:
            continue
        node, kind = m.group(2), m.group(1)
        if kind == "completed" and node.startswith(stage_prefix) and node.count(".") >= 1:
            last = node
    return last


def record(run_dir, stage, attempt):
    attempt = int(attempt)
    log = run_dir / "server.log"
    checkout = subprocess.check_output(["git", "rev-parse", "--show-toplevel"], text=True).strip()
    storage = Path(os.environ.get("FABRO_STORAGE_DIR", Path.home() / ".fabro" / "storage"))
    # Find the active log that matches this checkout.
    matched = None
    for candidate in storage.glob("scratch/*/runtime/stages/*@*/server.log"):
        body = candidate.read_text(errors="replace")
        if f'working_directory="{checkout}" provider=local' in body:
            matched = candidate
            break
    log = matched or log
    kind = "unknown"
    prefix = ""
    if log.exists():
        # Derive the run id from the parent dir name (run{...}).
        for line in log.read_text(errors="replace").splitlines():
            if "will_retry=false" in line:
                reason = line.partition(' error="')[2].rpartition('" will_retry=false')[0]
                kind = route.classify(reason)
        last = last_completed_stage(log, "")
    else:
        last = "discovery"

    snapshot = RECOVERY_DIR / f"{time.strftime('%Y%m%d%H%M%S')}-{stage}-{attempt}"
    snapshot.mkdir(mode=0o700, parents=True, exist_ok=True)
    for name, args in [("head", ["rev-parse", "HEAD"]),
                       ("status", ["status", "--short", "--untracked-files=all"]),
                       ("changes.patch", ["diff", "--no-ext-diff", "--binary", "HEAD"])]:
        with (snapshot / name).open("wb") as target:
            subprocess.run(["git", *args], stdout=target, check=True, cwd=REPO)

    resume = {
        "run": log.parent.parent.parent.name if log.exists() else "unknown",
        "stage": stage,
        "attempt": attempt,
        "class": kind,
        "last_completed_stage": last,
        "stop": kind in {"source", "blocked", "unknown"},
        "snapshot": str(snapshot),
    }
    (snapshot / "resume.json").write_text(json.dumps(resume, indent=2))
    print(f"[resume] stage={stage} attempt={attempt} class={kind} last_completed={last} stop={resume['stop']}")


def write_memory(milestone, checkpoint):
    memory = {}
    if MEMORY.is_file():
        try:
            memory = json.loads(MEMORY.read_text(encoding="utf-8"))
        except (json.JSONDecodeError, OSError):
            memory = {}
    entry = {"milestone": milestone, "checkpoint": checkpoint,
             "epoch": time.monotonic(), "head": subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()}
    memory.setdefault("history", []).append(entry)
    memory["last"] = entry
    memory.setdefault("milestones", {}).setdefault(milestone, {})[checkpoint] = entry
    MEMORY.parent.mkdir(mode=0o700, parents=True, exist_ok=True)
    MEMORY.write_text(json.dumps(memory, indent=2, ensure_ascii=False))
    print(f"[memory] {milestone}/{checkpoint}")


def main():
    args = sys.argv[1:]
    if args == ["--last-active"]:
        milestone = args[1] if len(args) > 1 else ""
        if MEMORY.is_file():
            try:
                data = json.loads(MEMORY.read_text(encoding="utf-8"))
                print(data.get("last", {}).get("checkpoint", "unknown"))
                return
            except (json.JSONDecodeError, OSError):
                pass
        print("unknown")
        return
    if len(args) >= 3 and args[0] == "--record":
        stage, attempt = args[1], args[2]
        run_dir = REPO / ".fabro"  # fallback root; real scan uses storage logs
        record(run_dir, stage, attempt)
        return
    if len(args) >= 2 and args[0] == "--write-memory":
        write_memory(args[1], args[2])
        return
    sys.exit("resume.py: need --record <stage> <attempt> | --write-memory <milestone> <ckpt> | --last-active")


if __name__ == "__main__":
    main()
