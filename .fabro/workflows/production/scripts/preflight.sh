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

if [[ "${1:-}" == --incident-m7 ]]; then
    git merge-base --is-ancestor a10486d df9ca15cc73ccdc1a1734fa438b581ea50c20d23
    git merge-base --is-ancestor df9ca15cc73ccdc1a1734fa438b581ea50c20d23 HEAD
    bash "$scripts/capture-baseline.sh" --expect-active m7
    if [[ -n "$(git status --porcelain -- AGENTS.md .fabro/workflows/production)" ]]; then
        printf 'Commit the recovery workflow separately before continuing M7.\n' >&2
        exit 1
    fi
else
    active="$(bash "$scripts/capture-baseline.sh" --active)"
    if [[ "$active" != m5 ]]; then
        printf '[preflight] This entry point starts at M5. First open milestone: %s.\n' "$active" >&2
        if [[ "$active" == m7 ]]; then
            printf '[preflight] For the interrupted M7 run, use bash .fabro/workflows/production/recovery/launch-m7.sh\n' >&2
        fi
        exit 1
    fi
    dirty="$(git status --porcelain --untracked-files=all)"
    if [[ -n "$dirty" ]]; then
        printf '[preflight] Run from a committed checkout. Pending changes:\n%s\n' "$dirty" >&2
        exit 1
    fi
fi
printf '[preflight] HEAD=%s\n' "$(git rev-parse HEAD)"
command -v cargo >/dev/null
test -f AGENTS.md
test -s "$scripts/cargo-gate-baseline.txt"

"$fabro" validate .fabro/workflows/production/workflow.fabro
"$fabro" validate .fabro/workflows/production/milestones/milestone.fabro
bash "$scripts/test-gate-scenarios.sh"
python3 "$scripts/../recovery/render.py" --check
python3 "$scripts/../recovery/route.py" --check-models
printf '[preflight] OK\n'
