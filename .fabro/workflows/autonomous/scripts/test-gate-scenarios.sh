#!/usr/bin/env bash
# Call-through to the canonical production script (single source of truth).
exec bash .fabro/workflows/production/scripts/test-gate-scenarios.sh "$@"
