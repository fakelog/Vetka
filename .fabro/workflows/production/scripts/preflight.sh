#!/usr/bin/env bash
# Verify the checkout and deterministic gate wiring before starting an agent.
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

dirty="$(git status --porcelain --untracked-files=all)"
if [[ -n "$dirty" ]]; then
    printf '[preflight] Run from a committed checkout. Pending changes:\n%s\n' "$dirty" >&2
    exit 1
fi
printf '[preflight] HEAD=%s\n' "$(git rev-parse HEAD)"
command -v cargo >/dev/null
test -f AGENTS.md
test -s "$scripts/cargo-gate-baseline.txt"

"$fabro" validate .fabro/workflows/production/workflow.fabro
"$fabro" validate .fabro/workflows/production/milestones/milestone.fabro
bash "$scripts/test-gate-scenarios.sh"
printf '[preflight] OK\n'
