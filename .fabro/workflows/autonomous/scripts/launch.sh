#!/usr/bin/env bash
# Verified single entry point for the universal autonomous Vetka workflow.
#
#   bash .fabro/workflows/autonomous/scripts/launch.sh '<произвольная цель>'
#
# Resolves the installed Fabro binary, runs the autonomous preflight (version
# pin, cargo on PATH, cargo-gate baseline file, graph validation, the
# gate-scenario suite, recovery/render.py --check, and the project-memory /
# recovery checkpoint dirs), resolves the active milestone's dependency
# baseline, and starts exactly one Fabro run whose only external input is the
# goal. The goal flows into the graph as {{ goal }} and through the plan.sh
# command node, which re-derives the active milestone + file decomposition and
# writes the durable Discovery handoff + memory checkpoint the stage reads.
set -euo pipefail
cd "$(dirname "$0")/../../../.."
goal="${1:?launch.sh: a goal argument is required}"
fabro="${FABRO_BIN:-fabro}"
"$fabro" --version >/dev/null
bash .fabro/workflows/autonomous/scripts/preflight.sh
printf '[launch] goal: %s\n' "$goal"
active="$(bash .fabro/workflows/production/scripts/capture-baseline.sh --active)"
printf '[launch] active milestone: %s\n' "$active"
exec "$fabro" run .fabro/workflows/autonomous/workflow.toml \
    --goal "$goal" \
    --environment vetka-local --provider litellm \
    --no-upgrade-check
