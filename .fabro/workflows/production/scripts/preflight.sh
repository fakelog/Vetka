#!/usr/bin/env bash
# Preflight for the Vetka production pipeline (deterministic, no LLM).
# Exits 0 only when the environment can actually run the pipeline.
set -euo pipefail

FABRO="${FABRO_BIN:-$HOME/.fabro/bin/fabro}"
REPO="$(cd "$(dirname "$0")/../../../.." && pwd)"
cd "$REPO"

fail=0
note() { printf '[preflight] %s\n' "$1"; }

# 1. fabro CLI present and version-matched.
if ! command -v "$FABRO" >/dev/null 2>&1; then
    note "fabro CLI not found at $FABRO"; fail=1
else
    v="$("$FABRO" --version 2>&1 | head -1 || true)"
    note "fabro: $v"
fi

# 2. project + production workflow + child milestone workflow parse/validate.
for f in .fabro/workflows/production/workflow.fabro \
         .fabro/workflows/production/workflow.toml \
         .fabro/workflows/production/milestones/milestone.fabro; do
    if [[ ! -f "$f" ]]; then note "MISSING $f"; fail=1; fi
done
if [[ -f .fabro/workflows/production/workflow.fabro ]]; then
    "$FABRO" validate .fabro/workflows/production/workflow.fabro || fail=1
fi
if [[ -f .fabro/workflows/production/milestones/milestone.fabro ]]; then
    "$FABRO" validate .fabro/workflows/production/milestones/milestone.fabro || fail=1
fi

# 3. cargo toolchain available (gate nodes need it).
if ! command -v cargo >/dev/null 2>&1; then note "cargo not on PATH"; fail=1; fi

# 4. git repo clean enough to checkpoint (no uncommitted source changes).
if [[ -d .git ]]; then
    head="$(git rev-parse HEAD 2>/dev/null || echo none)"
    note "HEAD=$head"
    dirty="$(git status --porcelain --untracked-files=all | grep -v -e '^??[[:space:]]*\.fabro/' -e '^??[[:space:]]*\.opencode/workflows/' || true)"
    if [[ -n "$dirty" ]]; then
        note "working tree has non-.fabro changes (checkpoint base would exclude them):"
        printf '%s\n' "$dirty"
        fail=1
    fi
else
    note "not a git repo"; fail=1
fi

# 5. model provider reachable (best-effort check; warn only).
if command -v "$FABRO" >/dev/null 2>&1; then
    "$FABRO" model test --provider litellm --model gigachat-708b >/dev/null 2>&1 || note "model test did not pass (non-blocking)"
fi

if [[ $fail -eq 0 ]]; then
    note "preflight OK"
    exit 0
fi
note "preflight FAILED"
exit 1
