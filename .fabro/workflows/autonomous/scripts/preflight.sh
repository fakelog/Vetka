#!/usr/bin/env bash
# Autonomous-workflow preflight. Verifies the checkout, the Fabro version pin,
# the cargo-gate baseline file, and the durable memory/checkpoint dirs the
# workflow appends to. Unlike the production preflight it TOLERATES a dirty
# tree (the LAPS working-tree changes it preserves are expected) but it still
# requires the dependency baseline of the active milestone to resolve.
set -euo pipefail

scripts="$(cd "$(dirname "$0")" && pwd)"
cd "$scripts/../../../.."
fabro="${FABRO_BIN:-fabro}"
version="$("$fabro" --version)"
printf '[preflight] %s\n' "$version"
case "$version" in
    'fabro 0.254.0 (497aaba '*) ;;
    *) printf '[preflight] This workflow targets Fabro 0.254.0 (497aaba)\n' >&2; exit 1 ;;
esac

memory_dir="$(git rev-parse --absolute-git-dir)/vetka-memory.d"
mkdir -p -m 0700 "$memory_dir"
recovery_dir="$(git rev-parse --absolute-git-dir)/vetka-recovery"
mkdir -p -m 0700 "$recovery_dir"

command -v cargo >/dev/null
test -f AGENTS.md
test -s "$scripts/cargo-gate-baseline.txt"

"$fabro" validate "$scripts/../workflow.fabro"
"$fabro" validate "$scripts/../milestones/milestone.fabro"
bash "$scripts/../../production/scripts/test-gate-scenarios.sh" >/dev/null
python3 "$scripts/../../production/recovery/render.py" --check
python3 "$scripts/../../production/recovery/route.py" --check-models
python3 "$scripts/completion-check.py" m7 2>/dev/null || true
printf '[preflight] HEAD=%s active=%s\n' "$(git rev-parse HEAD)" "$(bash "$scripts/../../production/scripts/capture-baseline.sh" --active)"
printf '[preflight] OK\n'
