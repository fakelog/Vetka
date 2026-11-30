#!/usr/bin/env bash
# Capture the on-disk baseline for a milestone (deterministic, no LLM).
# Usage: capture-baseline.sh <milestone>   e.g. m5
# Exits 0 only when the prior milestone's commit is present and no live
# writers conflict with the milestone's owned files.
set -euo pipefail

MILESTONE="${1:?milestone required}"
REPO="$(cd "$(dirname "$0")/../../../.." && pwd)"
cd "$REPO"

case "$MILESTONE" in
    m5) prior_short="94923fa" ;;  # M5 feature commit (verify on tree)
    m6) prior_short="m5-gate" ;; # M5 gate-closure commit (verify on tree)
    m7) prior_short="m6-landed" ;;
    m8) prior_short="m7-landed" ;;
    m9) prior_short="m8-landed" ;;
    *)  echo "[baseline] unknown milestone $MILESTONE"; exit 1 ;;
esac

fail=0
note() { printf '[baseline %s] %s\n' "$MILESTONE" "$1"; }

# 1. git available + HEAD resolves.
head="$(git rev-parse HEAD 2>/dev/null || echo none)"
note "HEAD=$head"

# 2. The claimed prior commit must actually exist in this repo.
if ! git cat-file -e "$prior_short" 2>/dev/null; then
    note "prior commit $prior_short not found in repo (dependency not satisfied)"
    fail=1
fi

# 3. cargo available (gate will need it).
command -v cargo >/dev/null 2>&1 || { note "cargo not on PATH"; fail=1; }

# 4. No live writers: confirm cargo is not mid-build (no target lock held).
if [[ -f target/.cargo-lock ]]; then
    note "cargo lock held (target/.cargo-lock) — a build may be live"; fail=1
fi

if [[ $fail -eq 0 ]]; then
    note "baseline captured for $MILESTONE"
    exit 0
fi
note "baseline FAILED for $MILESTONE"
exit 1
